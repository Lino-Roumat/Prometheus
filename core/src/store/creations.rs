//! What a model made, as far as it is saved apart from the answer it is in. The screen finds the things
//! themselves in the answers, see src/panel/find.ts.

use super::links::{self, Version};
use super::made::{self, MadeFile, FILE};
use super::Store;
use crate::problem::{Problem, Result};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The most one creation may keep, in letters.
const MOST: i64 = 2_500_000;
/// About how many letters of answers go to the screen at once. More chats come when it asks again.
const AT_ONCE: usize = 1_000_000;
/// Yield the database even when thousands of chats have no creations.
const CHAT_BATCH: usize = 256;

/// How the person wants it listed. Only what is given is changed.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct CreationMark {
    pub pinned: Option<bool>,
    /// Put away. Older versions called it hidden, and so does the saved data.
    pub hidden: Option<bool>,
    pub deleted: Option<bool>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Marked {
    pub id: String,
    pub pinned: bool,
    pub hidden: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub deleted: bool,
}

/// All that is saved about one, for the export.
#[derive(Serialize, Debug)]
pub struct Saved {
    #[serde(flatten)]
    mark: Marked,
    kept: BTreeMap<String, String>,
}

/// An answer that may hold something a model made, with just enough to find it.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Maker {
    pub id: String,
    pub body: String,
    pub created_at: i64,
    pub steps: Vec<StepAt>,
    /// It was written before its chat was branched off, and is only here because a change after it needs it.
    pub copied: bool,
    /// The model wrote it to its end.
    pub ended: bool,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
#[serde(untagged)]
pub enum StepAt {
    Position { round: i64, #[serde(rename = "bodyAt")] body_at: i64 },
    Play(super::Step),
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ChatMakers {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_project: Option<String>,
    pub chat_id: String,
    pub answers: Vec<Maker>,
    /// What it holds of creations besides the words of its answers.
    pub versions: Vec<Version>,
}

#[derive(Serialize, Debug, Default)]
pub struct Makers {
    /// Only combine batches from the same revision.
    pub revision: String,
    pub chats: Vec<ChatMakers>,
    pub marked: Vec<Marked>,
    /// The files of projects that a model wrote. Summary pages omit their text.
    pub files: Vec<MadeFile>,
    /// Where to go on, when there is more.
    pub next: Option<usize>,
}

/// How a change to something from before begins, see src/panel/edits.ts.
const CHANGES: &str = "<<<<";

/// Makes sure there is a row for a creation. The first part of its id is the answer it is in.
pub(super) fn known(tx: &Transaction, id: &str) -> Result<()> {
    // one that outlived the chat it was made in belongs to a chat that has it
    let sql = "SELECT chat_id FROM messages WHERE id = ?1
        UNION ALL SELECT m.chat_id FROM links l JOIN message_files x ON x.file_id = l.file_id JOIN messages m ON m.id = x.message_id WHERE l.creation_id = ?2 LIMIT 1";
    let chat: Option<String> = tx.query_row(sql, [links::answer_of(id), id], |r| r.get(0)).optional()?;
    let chat = chat.ok_or_else(|| Problem::new("not_found"))?;
    tx.execute("INSERT INTO creations (id, chat_id) VALUES (?1, ?2) ON CONFLICT DO NOTHING", params![id, chat])?;
    Ok(())
}

/// Where this is kept. A file of a project that runs is no part of any answer, so it has a place of its own.
fn place(id: &str) -> (&'static str, &'static str, &str) {
    id.strip_prefix(FILE).map_or(("kept", "creation_id", id), |file| ("file_kept", "file_id", file))
}

/// A connection-local revision, rolled back with the write. Streaming tokens, drafts and
/// unrelated settings must not keep restarting a long read. Finished answers update their chat.
pub(super) fn watch(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TEMP TABLE maker_revision (value INTEGER NOT NULL);
        INSERT INTO maker_revision VALUES (0);")?;
    for table in ["chats", "projects", "creations", "links", "made_files"] {
        for event in ["INSERT", "UPDATE", "DELETE"] {
            db.execute_batch(&format!("CREATE TEMP TRIGGER makers_{table}_{event} AFTER {event} ON main.{table}
                BEGIN UPDATE maker_revision SET value = value + 1; END;"))?;
        }
    }
    db.execute_batch("CREATE TEMP TRIGGER makers_files_UPDATE AFTER UPDATE ON main.files WHEN EXISTS (SELECT 1 FROM main.made_files WHERE file_id = NEW.id)
        BEGIN UPDATE maker_revision SET value = value + 1; END;")?;
    Ok(())
}

/// Also distinguish commits made through another connection.
pub(super) fn revision(db: &Connection) -> Result<String> {
    Ok(db.query_row("SELECT value || ':' || data_version FROM maker_revision, pragma_data_version",
        [], |r| r.get(0))?)
}

impl Store {
    /// What the person did in it last time. `id` is a creation, or "file/" and a file.
    pub fn kept(&self, id: &str) -> Result<BTreeMap<String, String>> {
        let (table, by, id) = place(id);
        let db = self.db();
        let mut q = db.prepare_cached(&format!("SELECT name, value FROM {table} WHERE {by} = ?1"))?;
        let all = q.query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        Ok(all)
    }

    /// Changes only the names that are given. None takes a name away.
    pub fn keep(&self, id: &str, changes: &BTreeMap<String, Option<String>>) -> Result<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let (table, by, own) = place(id);
        if own == id {
            known(&tx, id)?;
        } else {
            tx.query_row("SELECT 1 FROM files WHERE id = ?1", [own], |_| Ok(()))?;
        }
        for (name, value) in changes {
            match value {
                Some(v) => tx.execute(&format!("INSERT INTO {table} ({by}, name, value) VALUES (?1, ?2, ?3) ON CONFLICT DO UPDATE SET value = excluded.value"), params![own, name, v])?,
                None => tx.execute(&format!("DELETE FROM {table} WHERE {by} = ?1 AND name = ?2"), params![own, name])?,
            };
        }
        let size: i64 = tx.query_row(&format!("SELECT coalesce(sum(length(name) + length(value)), 0) FROM {table} WHERE {by} = ?1"), [own], |r| r.get(0))?;
        if size > MOST {
            return Err(Problem::new("creation_full"));
        }
        tx.commit()?;
        Ok(())
    }

    pub fn forget_kept(&self, id: &str) -> Result<()> {
        let (table, by, id) = place(id);
        self.db().execute(&format!("DELETE FROM {table} WHERE {by} = ?1"), [id])?;
        Ok(())
    }

    pub fn mark_creation(&self, id: &str, m: &CreationMark) -> Result<()> {
        if let Some(file) = id.strip_prefix(FILE) {
            return made::mark(&self.db(), file, m);
        }
        let mut db = self.db();
        let tx = db.transaction()?;
        known(&tx, id)?;
        tx.execute("UPDATE creations SET pinned = coalesce(?2, pinned), hidden = coalesce(?3, hidden), deleted = coalesce(?4, deleted) WHERE id = ?1", params![id, m.pinned, m.hidden, m.deleted])?;
        if m.deleted == Some(true) {
            tx.execute("DELETE FROM kept WHERE creation_id = ?1", [id])?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn creations(&self) -> Result<Vec<Saved>> {
        let marks = Self::listed(&self.db(), &format!("SELECT id, pinned, hidden, deleted FROM creations UNION ALL {} ORDER BY id", made::MARKED))?;
        marks.into_iter().map(|mark| Ok(Saved { kept: self.kept(&mark.id)?, mark })).collect()
    }

    pub(super) fn listed(db: &Connection, which: &str) -> Result<Vec<Marked>> {
        let mut q = db.prepare(which)?;
        let all = q.query_map([], |r| Ok(Marked { id: r.get(0)?, pinned: r.get(1)?, hidden: r.get(2)?, deleted: r.get(3)? }))?.collect::<rusqlite::Result<_>>()?;
        Ok(all)
    }

    /// The finished answers with a block of code in them, from the version of each chat that is on screen.
    /// A branch only counts for what was written in it, or everything before it would be there twice. When that is
    /// a change to something from before, what was copied comes along.
    /// `from` is how many chats to pass over, the one used last being the first. `project` for only its chats.
    pub fn makers(&self, from: usize, project: Option<&str>) -> Result<Makers> {
        self.maker_page(from, project, false)
    }

    /// The summary cursor counts file headers first, then chats. Older callers
    /// retain the original chat-only cursor and full first response.
    pub fn maker_page(&self, from: usize, project: Option<&str>, summary: bool) -> Result<Makers> {
        let mut connection = self.db();
        let db = connection.transaction()?;
        let revision = revision(&db)?;
        let mut out = Makers { revision, ..Makers::default() };
        if from == 0 {
            out.marked = Self::listed(&db, &format!("SELECT * FROM (SELECT id, pinned, hidden, deleted FROM creations UNION ALL {}) WHERE pinned OR hidden OR deleted", made::MARKED))?;
            if !summary {
                out.files = made::listed(&db, project, None)?;
            }
        }
        let headers = if summary { made::count(&db, project)? } else { 0 };
        if from < headers {
            out.files = made::listed(&db, project, Some(from))?;
            out.next = Some(from + out.files.len());
            db.commit()?;
            return Ok(out);
        }
        let ids = db.prepare("SELECT c.id, p.id FROM chats c
            LEFT JOIN projects p ON p.id = c.project_id AND p.folder IS NOT NULL AND c.folder IS NULL
            WHERE ?1 IS NULL OR c.project_id = ?1 ORDER BY c.updated_at DESC, c.id LIMIT ?2 OFFSET ?3")?
            .query_map(params![project, CHAT_BATCH as i64 + 1, (from - headers) as i64],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
        // Keep the active chain on the outside of the join. Otherwise SQLite
        // may scan every message in the database once per chat.
        let mut line = db.prepare(
            "WITH RECURSIVE line (id, parent, depth) AS (
               SELECT m.id, m.parent_id, 0 FROM chats c JOIN messages m ON m.id = c.head WHERE c.id = ?1
               UNION ALL SELECT m.id, m.parent_id, depth + 1 FROM line JOIN messages m ON m.id = line.parent)
             SELECT m.id, m.body, m.created_at, m.copy_of IS NOT NULL, m.state = 'done' AND m.problem IS NULL FROM line CROSS JOIN messages m ON m.id = line.id
             WHERE m.role = 'assistant' AND m.state NOT IN ('waiting', 'running') AND (instr(m.body, '```') OR instr(m.body, '~~~')
               OR (?2 AND EXISTS (SELECT 1 FROM steps s WHERE s.message_id = m.id AND s.tool = 'show_app' AND s.state = 'done'))
               OR EXISTS (SELECT 1 FROM message_files x JOIN links l ON l.file_id = x.file_id WHERE x.message_id = m.id AND l.creation_id IS NOT NULL)) ORDER BY depth DESC",
        )?;
        let mut steps = db.prepare("SELECT id, round, tool, state,
            CASE WHEN ?2 AND tool = 'show_app' AND state = 'done' THEN shown END,
            body_at, thinking_at, total_ms FROM steps WHERE message_id = ?1 ORDER BY position")?;
        let mut size = 0;
        for (n, (chat, linked_project)) in ids.iter().enumerate() {
            let plays = summary && linked_project.is_some();
            if n == CHAT_BATCH || size > AT_ONCE {
                out.next = Some(from + n);
                break;
            }
            let mut answers = line.query_map(params![chat, plays], |r| Ok(Maker { id: r.get(0)?, body: r.get(1)?, created_at: r.get(2)?, copied: r.get(3)?, ended: r.get(4)?, steps: vec![] }))?.collect::<rusqlite::Result<Vec<_>>>()?;
            if !answers.iter().any(|a| !a.copied && a.body.contains(CHANGES)) {
                answers.retain(|a| !a.copied);
            }
            for a in &mut answers {
                size += a.body.len();
                a.steps = steps.query_map(params![a.id, plays], |r| {
                    let rusqlite::types::ValueRef::Text(shown) = r.get_ref(4)? else {
                        return Ok(StepAt::Position { round: r.get(1)?, body_at: r.get(5)? });
                    };
                    size += shown.len();
                    Ok(StepAt::Play(super::steps::read(r)?))
                })?.collect::<rusqlite::Result<_>>()?;
            }
            if !answers.is_empty() {
                let versions = links::versions(&db, chat)?;
                size += versions.iter().map(|v| v.content.len()).sum::<usize>();
                out.chats.push(ChatMakers { linked_project: linked_project.clone(), chat_id: chat.clone(), answers, versions });
            }
        }
        drop((line, steps));
        db.commit()?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn even_empty_chats_yield_and_only_the_active_history_is_listed() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(&folder.path().join("batch.db")).unwrap();
        for n in 0..=CHAT_BATCH {
            store.db().execute("INSERT INTO chats (id, title, effort, created_at, updated_at) VALUES (?1, '', 'off', 1, ?2)", params![format!("c{n}"), n as i64]).unwrap();
        }
        store.db().execute_batch("INSERT INTO messages (id, chat_id, role, body, state, created_at) VALUES
            ('old', 'c0', 'assistant', '~~~old', 'done', 1),
            ('live', 'c0', 'assistant', '~~~live', 'done', 2);
            UPDATE chats SET head = 'live' WHERE id = 'c0';").unwrap();
        let first = store.makers(0, None).unwrap();
        assert_eq!(first.next, Some(CHAT_BATCH));
        assert!(first.chats.is_empty());
        let last = store.makers(first.next.unwrap(), None).unwrap();
        assert_eq!(last.next, None);
        assert_eq!(last.chats.len(), 1);
        assert_eq!(last.chats[0].answers.len(), 1);
        assert_eq!(last.chats[0].answers[0].id, "live");
    }

    #[test]
    fn only_committed_changes_to_the_list_invalidate_a_batch() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("batch.db");
        let store = Store::open(&file).unwrap();
        store.db().execute_batch("WITH RECURSIVE seq(i) AS (VALUES(0) UNION ALL SELECT i+1 FROM seq WHERE i<999)
            INSERT INTO chats(id,title,effort,created_at,updated_at,head)
            SELECT 'c'||i,'Room','off',i,i,'m'||i FROM seq;
            INSERT INTO messages(id, chat_id, role, body, state, created_at)
            SELECT head, id, 'assistant', '~~~html', 'done', created_at FROM chats;").unwrap();
        let first = store.makers(0, None).unwrap();
        let next = first.next.unwrap();
        store.db().execute_batch("BEGIN; UPDATE chats SET updated_at=2000 WHERE id='c0'; ROLLBACK;
            INSERT INTO settings VALUES ('theme','null');").unwrap();
        assert_eq!(store.makers(next, None).unwrap().revision, first.revision);
        store.db().execute("UPDATE chats SET updated_at=2000 WHERE id='c0'", []).unwrap();
        let moved = store.makers(next, None).unwrap();
        assert_ne!(moved.revision, first.revision);
        let fresh = store.makers(0, None).unwrap();
        assert_eq!(fresh.chats[0].chat_id, "c0");
        assert_eq!(fresh.revision, moved.revision);
        store.delete_chat("c999", None).unwrap();
        let deleted = store.makers(next, None).unwrap();
        assert_ne!(deleted.revision, fresh.revision);
        store.mark_creation("m0/0", &CreationMark { pinned: Some(true), ..Default::default() }).unwrap();
        let marked = store.makers(0, None).unwrap();
        assert_ne!(marked.revision, deleted.revision);
        assert!(marked.marked[0].pinned);
        Connection::open(&file).unwrap().execute("UPDATE chats SET updated_at=3000 WHERE id='c1'", []).unwrap();
        assert_ne!(store.makers(next, None).unwrap().revision, marked.revision);
    }

    #[test]
    fn many_answers_come_in_parts() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(&folder.path().join("a.db")).unwrap();
        for n in 1..=3 {
            let body = format!("```js\n{}\n```", "x".repeat(AT_ONCE * 2 / 3));
            store.db().execute_batch(&format!("INSERT INTO chats (id, title, effort, created_at, updated_at, head) VALUES ('c{n}', '', 'off', 1, {n}, 'm{n}');
                INSERT INTO messages (id, chat_id, role, body, state, created_at) VALUES ('m{n}', 'c{n}', 'assistant', '{body}', 'done', 1);")).unwrap();
        }
        let ids = |m: &Makers| m.chats.iter().map(|c| c.chat_id.clone()).collect::<Vec<_>>();
        let first = store.makers(0, None).unwrap();
        assert_eq!((ids(&first), first.next), (vec!["c3".to_string(), "c2".into()], Some(2)));
        let last = store.makers(2, None).unwrap();
        assert_eq!((ids(&last), last.next), (vec!["c1".to_string()], None));
    }
}
