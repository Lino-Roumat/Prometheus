//! Messages that go for good: an answer that a newer one took the place of, and what the person deleted. A chat
//! keeps one line of messages, so every message on another line goes, with all that hangs on it.

use super::{files, links, messages, Brought, State, Store, JOB};
use crate::problem::{Problem, Result};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::HashSet;

/// Other chats that hear of it.
#[derive(Default, Debug, PartialEq)]
pub struct Gone {
    /// Threads that only an answer that is gone had given work.
    pub threads: Vec<String>,
    /// The chats that waited for a job of this one which is gone.
    pub givers: Vec<String>,
}

/// The message with everything before it, back to the first question.
const LINE: &str = "WITH RECURSIVE line (id) AS (SELECT ?2 UNION ALL SELECT m.parent_id FROM line JOIN messages m ON m.id = line.id WHERE m.parent_id IS NOT NULL)";

fn all<T: rusqlite::types::FromSql>(db: &Connection, sql: &str, args: impl rusqlite::Params) -> Result<Vec<T>> {
    Ok(db.prepare_cached(sql)?.query_map(args, |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

/// The threads these messages gave work to, and those whose results they brought.
fn shared_out(db: &Connection, ids: &[String]) -> Result<(HashSet<String>, HashSet<String>)> {
    let (mut given, mut brought) = (HashSet::new(), HashSet::new());
    for id in ids {
        given.extend(all::<Option<String>>(db, "SELECT json_extract(t.value, '$.chat') FROM steps s, json_each(s.shown, '$.threads') t WHERE s.message_id = ?1 AND s.tool = 'start_threads'", [id])?.into_iter().flatten());
        let brings: Option<String> = db.query_row("SELECT brings FROM messages WHERE id = ?1", [id], |r| r.get(0))?;
        let brings: Vec<Brought> = brings.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        brought.extend(brings.into_iter().map(|b| b.thread));
    }
    Ok((given, brought))
}

/// Deletes every message of a chat but `end` and what led to it.
fn keep_line(tx: &Connection, chat: &str, end: &str) -> Result<Gone> {
    let ids: Vec<String> = all(tx, &format!("{LINE} SELECT id FROM messages WHERE chat_id = ?1 AND id NOT IN (SELECT id FROM line)"), [chat, end])?;
    if ids.is_empty() {
        return Ok(Gone::default());
    }
    let stays: Vec<String> = all(tx, &format!("{LINE} SELECT id FROM messages WHERE chat_id = ?1 AND id IN (SELECT id FROM line)"), [chat, end])?;
    let mut gone = Gone::default();

    // what they gave out is not waited for any more, unless an answer that stays gave it as well
    let ((given, brought), (still, there)) = (shared_out(tx, &ids)?, shared_out(tx, &stays)?);
    for thread in given.difference(&still) {
        if tx.execute("UPDATE jobs SET brought = 1 WHERE main_id = ?1 AND thread_id = ?2 AND brought = 0", [chat, thread])? > 0 {
            gone.threads.push(thread.clone());
        }
    }
    // and what they brought for one that stays comes again
    for thread in brought.difference(&there).filter(|t| still.contains(*t)) {
        tx.execute("UPDATE jobs SET brought = 0 WHERE main_id = ?1 AND thread_id = ?2", [chat, thread])?;
    }
    let mut had: Vec<String> = vec![];
    let mut job = false;
    for id in &ids {
        had.extend(all(tx, "SELECT file_id FROM message_files WHERE message_id = ?1", [id])?);
        had.extend(links::of_answer(tx, id)?);
        job |= tx.query_row("SELECT written_by IS ?2 FROM messages WHERE id = ?1", [id, JOB], |r| r.get::<_, bool>(0))?;
    }
    if job {
        gone.givers = all(tx, "SELECT DISTINCT main_id FROM jobs WHERE thread_id = ?1 AND brought = 0", [chat])?;
        tx.execute("UPDATE jobs SET brought = 1 WHERE thread_id = ?1", [chat])?;
    }

    // one by one, because a long line would be more than SQLite follows by itself
    for id in &ids {
        tx.execute("UPDATE messages SET parent_id = NULL WHERE id = ?1", [id])?;
    }
    for id in &ids {
        tx.execute("DELETE FROM messages WHERE id = ?1", [id])?;
    }
    tx.execute("DELETE FROM words WHERE chat_id = ?1 AND message_id <> '' AND message_id NOT IN (SELECT id FROM messages WHERE chat_id = ?1)", [chat])?;
    files::drop_unused(tx, &had)?;
    // one that was changed or brought elsewhere outlives the answer it was made in
    tx.execute(
        "DELETE FROM creations WHERE chat_id = ?1 AND NOT EXISTS (SELECT 1 FROM messages WHERE id = substr(creations.id, 1, instr(creations.id, '/') - 1))
           AND NOT EXISTS (SELECT 1 FROM links l JOIN message_files x ON x.file_id = l.file_id WHERE l.creation_id = creations.id)",
        [chat],
    )?;
    Ok(gone)
}

/// The end of the newest conversation from this message on. What a model finished comes before what it did not.
fn end_of(db: &Connection, id: &str) -> Result<String> {
    let mut end = id.to_string();
    let mut next = db.prepare_cached("SELECT id FROM messages WHERE parent_id = ?1 ORDER BY state = 'done' DESC, created_at DESC, rowid DESC LIMIT 1")?;
    while let Some(child) = next.query_row([&end], |r| r.get(0)).optional()? {
        end = child;
    }
    Ok(end)
}

/// What an answer that was not finished would have taken the place of: the answer before it, or the question before
/// that was edited. None when there is no such thing.
pub(super) fn earlier(db: &Connection, answer: &str) -> Result<Option<String>> {
    let sql = "SELECT o.id FROM messages m JOIN messages o ON o.chat_id = m.chat_id AND o.parent_id IS m.parent_id AND o.id <> m.id AND o.role = m.role WHERE m.id = ?1
        ORDER BY o.state = 'done' AND (o.role = 'assistant' OR EXISTS (SELECT 1 FROM messages a WHERE a.parent_id = o.id AND a.state = 'done')) DESC, o.created_at DESC, o.rowid DESC LIMIT 1";
    let mut q = db.prepare_cached(sql)?;
    if let Some(before) = q.query_row([answer], |r| r.get(0)).optional()? {
        return Ok(Some(before));
    }
    let question: Option<String> = db.query_row("SELECT parent_id FROM messages WHERE id = ?1", [answer], |r| r.get(0))?;
    Ok(question.map(|id| q.query_row([id], |r| r.get(0)).optional()).transpose()?.flatten())
}

/// The same for every chat, once at start: up to 1.25.2 a chat kept every version. What is on the screen stays.
pub(super) fn tidy(tx: &Connection) -> Result<()> {
    let old: Vec<String> = all(
        tx,
        "SELECT DISTINCT m.chat_id FROM messages m JOIN chats c ON c.id = m.chat_id JOIN messages h ON h.id = c.head
         WHERE h.state = 'done' GROUP BY m.chat_id, m.parent_id HAVING count(*) > 1",
        [],
    )?;
    for chat in old {
        let head: String = tx.query_row("SELECT head FROM chats WHERE id = ?1", [&chat], |r| r.get(0))?;
        keep_line(tx, &chat, &head)?;
    }
    Ok(())
}

impl Store {
    /// The newest answer is finished, so it takes the place of what was there before it.
    pub fn drop_earlier(&self, chat: &str) -> Result<Gone> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let head: Option<String> = tx.query_row("SELECT head FROM chats WHERE id = ?1", [chat], |r| r.get(0))?;
        let gone = head.map(|h| keep_line(&tx, chat, &h)).transpose()?.unwrap_or_default();
        tx.commit()?;
        Ok(gone)
    }

    /// The person wants the answer back that this unfinished one should have taken the place of. That one goes.
    pub fn bring_back(&self, answer: &str) -> Result<Gone> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let m = messages::load(&tx, answer)?;
        let end = end_of(&tx, &m.earlier.ok_or_else(|| Problem::new("bad_request"))?)?;
        // this is no activity, so the chat keeps its place in the list
        tx.execute("UPDATE chats SET head = ?2 WHERE id = ?1", params![m.chat_id, end])?;
        let gone = keep_line(&tx, &m.chat_id, &end)?;
        tx.commit()?;
        Ok(gone)
    }

    /// Deletes a question of the person with everything that came after it. None when nothing would be left.
    pub fn delete_message(&self, question: &str) -> Result<Option<Gone>> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let m = messages::load(&tx, question)?;
        if !m.from_person() {
            return Err(Problem::new("bad_request"));
        }
        let Some(before) = m.parent_id else { return Ok(None) };
        tx.execute("UPDATE chats SET head = ?2 WHERE id = ?1", params![m.chat_id, before])?;
        let gone = keep_line(&tx, &m.chat_id, &before)?;
        tx.commit()?;
        Ok(Some(gone))
    }

    /// The last answer a chat finished, on the line that is on the screen.
    pub fn last_done(&self, chat: &str) -> Result<Option<messages::Message>> {
        Ok(self.messages(chat)?.into_iter().rev().find(|m| m.role == "assistant" && m.state == State::Done))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Q1 has the answers A (old, with a creation) and B. After B come Q2 and C.
    fn old_data(db: &Connection, head: &str, state: &str) {
        db.execute_batch(&format!(
            "INSERT INTO chats (id, title, effort, created_at, updated_at, head) VALUES ('c', 'Tides', 'off', 1, 1, '{head}'), ('o', 'Other', 'off', 1, 1, 'x');
             INSERT INTO messages (id, chat_id, parent_id, role, body, state, created_at) VALUES
               ('q1', 'c', NULL, 'user', 'moon', 'done', 1), ('a', 'c', 'q1', 'assistant', 'older', 'done', 2), ('b', 'c', 'q1', 'assistant', 'newer', '{state}', 3),
               ('q2', 'c', 'b', 'user', 'sun', 'done', 4), ('d', 'c', 'q2', 'assistant', 'bright', 'done', 5), ('x', 'o', NULL, 'user', 'x', 'done', 1);
             INSERT INTO words (body, chat_id, message_id) VALUES ('Tides', 'c', ''), ('older', 'c', 'a'), ('newer', 'c', 'b'), ('x', 'o', 'x');
             INSERT INTO creations (id, chat_id) VALUES ('a/0', 'c'), ('a/9', 'c'), ('b/0', 'c');
             INSERT INTO files (id, name, kind, mime, size, text) VALUES ('f', 'Clock', 'text', 'text/plain', 1, 'x'), ('g', 'Boat', 'text', 'text/plain', 1, 'y');
             INSERT INTO links (file_id, creation_id, answer_id, act, local, created_at) VALUES ('f', 'a/0', 'a', 'changed', 0, 1), ('g', 'a/9', 'a', 'changed', 0, 1);
             INSERT INTO message_files (message_id, file_id, position) VALUES ('x', 'g', 0);"
        ))
        .unwrap();
    }

    fn left(store: &Store, sql: &str) -> Vec<String> {
        all(&store.db(), sql, []).unwrap()
    }

    #[test]
    fn older_versions_go_at_start_and_what_is_on_the_screen_stays() {
        for (head, stays) in [("d", vec!["b", "d", "q1", "q2", "x"]), ("a", vec!["a", "q1", "x"])] {
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("a.db");
            old_data(&Store::open(&file).unwrap().db(), head, "done");
            let store = Store::open(&file).unwrap();
            assert_eq!(left(&store, "SELECT id FROM messages ORDER BY id"), stays);
            if head == "d" {
                assert_eq!(left(&store, "SELECT message_id FROM words ORDER BY message_id"), ["", "b", "x"]);
                // another chat has a newer version of one of them, and nobody needs the other
                assert_eq!(left(&store, "SELECT id FROM creations ORDER BY id"), ["a/9", "b/0"]);
                assert_eq!(left(&store, "SELECT id FROM files"), ["g"]);
            }
            assert_eq!(store.messages("c").unwrap().last().unwrap().id, head);
        }
    }

    #[test]
    fn an_answer_that_was_not_finished_replaces_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.db");
        old_data(&Store::open(&file).unwrap().db(), "b", "stopped");
        let store = Store::open(&file).unwrap();
        assert_eq!(left(&store, "SELECT id FROM messages").len(), 6);
        assert_eq!(store.message("b").unwrap().earlier.as_deref(), Some("a"));
        assert_eq!(store.bring_back("b").unwrap(), Gone::default());
        assert_eq!(left(&store, "SELECT id FROM messages ORDER BY id"), ["a", "q1", "x"]);
        assert!(store.message("a").unwrap().earlier.is_none());
    }
}
