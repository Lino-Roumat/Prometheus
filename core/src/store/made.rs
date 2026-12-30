//! Files of a project that a model wrote. For the person these are crafts like what stands in an answer, so the page
//! of crafts lists them too. The file in the project is the only copy of the words.

use super::creations::CreationMark;
use super::{files::Prepared, projects, NewFile, Store};
use crate::problem::{Problem, Result};
use rusqlite::{params, Connection};
use serde::Serialize;

/// What the screen needs to list one, see `src/creations/state.ts`.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct MadeFile {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    pub at: i64,
    pub project_id: String,
    /// While that is still there.
    pub chat_id: Option<String>,
}

/// How a file is called where creations are meant as well.
pub(super) const FILE: &str = "file/";

/// All of them, or those of one project.
pub(super) fn count(db: &Connection, project: Option<&str>) -> Result<usize> {
    Ok(db.query_row("SELECT count(*) FROM made_files k JOIN project_files p ON p.file_id=k.file_id
        JOIN files f ON f.id=k.file_id WHERE f.text IS NOT NULL AND (?1 IS NULL OR p.project_id=?1)", [project], |r| r.get::<_, i64>(0))? as usize)
}

pub(super) fn listed(db: &Connection, project: Option<&str>, page: Option<usize>) -> Result<Vec<MadeFile>> {
    let sql = "SELECT f.id, f.name, CASE WHEN ?2 < 0 THEN f.text END, coalesce(f.changed_at, p.created_at), p.project_id, k.chat_id
        FROM made_files k JOIN files f ON f.id = k.file_id JOIN project_files p ON p.file_id = f.id
        WHERE f.text IS NOT NULL AND (?1 IS NULL OR p.project_id = ?1) ORDER BY 4 DESC, f.id, p.project_id LIMIT ?2 OFFSET ?3";
    let mut q = db.prepare_cached(sql)?;
    let all = q.query_map(params![project, if page.is_some() { 64 } else { -1 }, page.unwrap_or_default() as i64], |r| Ok(MadeFile { id: r.get(0)?, name: r.get(1)?, content: r.get(2)?, at: r.get(3)?, project_id: r.get(4)?, chat_id: r.get(5)? }))?;
    Ok(all.collect::<rusqlite::Result<_>>()?)
}

pub(super) const MARKED: &str = "SELECT 'file/' || file_id AS id, pinned, hidden, deleted FROM made_files";

pub(super) fn mark(db: &Connection, file: &str, m: &CreationMark) -> Result<()> {
    let sql = "UPDATE made_files SET pinned = coalesce(?2, pinned), hidden = coalesce(?3, hidden), deleted = coalesce(?4, deleted) WHERE file_id = ?1";
    if db.execute(sql, params![file, m.pinned, m.hidden, m.deleted])? == 0 {
        return Err(Problem::new("not_found"));
    }
    Ok(())
}

impl Store {
    /// One save, including the project link, search index and the entry in Crafts.
    pub(crate) fn save_craft(&self, new: NewFile, project: &str, chat: &str, local: bool) -> Result<String> {
        let file = Prepared::new(new)?;
        let mut db = self.db();
        let tx = db.transaction()?;
        let id = file.insert(&tx)?.id;
        projects::attach(&tx, project, &id)?;
        tx.execute("INSERT INTO made_files (file_id, chat_id, local) VALUES (?1, ?2, ?3)", params![id, chat, local])?;
        tx.commit()?;
        Ok(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::UPGRADES;

    #[test]
    fn saving_a_craft_is_all_or_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::open(&folder.path().join("a.db")).unwrap();
        store.db().execute_batch("INSERT INTO projects (id, name, icon, colour, created_at, updated_at) VALUES ('p', 'Garden', 'cube', 'green', 1, 1);
            INSERT INTO chats (id, title, effort, created_at, updated_at) VALUES ('c', 'Chat', 'off', 1, 1);").unwrap();
        let save = || {
            let new = NewFile { name: "plan.txt".into(), mime: "text/plain".into(), size: 8, text: Some("Gardenia".into()), data: None, zip: None, follows: false };
            store.save_craft(new, "p", "c", true)
        };
        let check = |count: usize| {
            assert_eq!(store.db().query_row("SELECT count(*) FROM files", [], |r| r.get::<_, i64>(0)).unwrap(), count as i64);
            assert_eq!(store.project("p").unwrap().files.len(), count);
            assert_eq!(store.makers(0, None).unwrap().files.len(), count);
            let page = store.workspace("Gardenia", serde_json::from_str(r#"{"kind":"document"}"#).unwrap()).unwrap();
            assert_eq!(serde_json::to_value(page).unwrap()["rows"].as_array().unwrap().len(), count);
        };
        for table in ["files", "project_files", "made_files"] {
            store.db().execute_batch(&format!("CREATE TRIGGER stop BEFORE INSERT ON {table} BEGIN SELECT RAISE(ABORT,'stop'); END;")).unwrap();
            assert!(save().is_err(), "{table}");
            store.db().execute_batch("DROP TRIGGER stop").unwrap();
            check(0);
            assert_eq!(store.project("p").unwrap().updated_at, 1);
            let id = save().unwrap();
            check(1);
            assert!(store.file(&id).unwrap().info.made);
            store.remove_project_file("p", &id).unwrap();
            check(0);
            store.db().execute("UPDATE projects SET updated_at = 1", []).unwrap();
        }
    }

    #[test]
    fn files_from_before_are_found_by_the_step_that_added_them() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.db");
        let old = Connection::open(&path).unwrap();
        for sql in &UPGRADES[..19] {
            old.execute_batch(sql).unwrap();
        }
        old.execute_batch(r#"PRAGMA user_version = 19;
            INSERT INTO projects (id, name, icon, colour, created_at, updated_at) VALUES ('p', 'Garden', 'cube', 'green', 1, 1);
            INSERT INTO chats (id, title, effort, created_at, updated_at, head) VALUES ('c', 'Chat', 'off', 1, 1, 'm');
            INSERT INTO messages (id, chat_id, role, body, state, created_at, place) VALUES ('m', 'c', 'assistant', 'Done. ```html Page', 'done', 1, 'local');
            INSERT INTO creations (id, chat_id, pinned) VALUES ('m/6', 'c', 1);
            INSERT INTO files (id, name, kind, mime, size, text) VALUES ('made', 'plan.md', 'text', 'text/plain', 4, 'Plan'), ('own', 'own.md', 'text', 'text/plain', 3, 'Own');
            INSERT INTO project_files (project_id, file_id, created_at) VALUES ('p', 'made', 5), ('p', 'own', 6);
            INSERT INTO steps (id, message_id, position, round, tool, inputs, state, shown, body_at, thinking_at) VALUES
              ('1', 'm', 0, 0, 'add_to_prometheus', '{}', 'done', '{"back":{"is":"new_file","project":"p","file":"made"}}', 0, 0),
              ('2', 'm', 1, 0, 'add_to_prometheus', '{}', 'done', '{"back":{"is":"new_file","project":"p","file":"made"}}', 0, 0),
              ('3', 'm', 2, 0, 'add_to_prometheus', '{}', 'done', '{"undone":true}', 0, 0),
              ('4', 'm', 3, 0, 'add_to_prometheus', '{}', 'failed', 'null', 0, 0),
              ('5', 'm', 4, 0, 'add_to_prometheus', '{}', 'stopped', 'cut {', 0, 0),
              ('6', 'm', 5, 0, 'show_project_file', '{}', 'done', '{"file":"own"}', 0, 0);"#).unwrap();
        drop(old);
        let store = Store::open(&path).unwrap();
        let all = store.makers(0, None).unwrap();
        assert_eq!(all.files.iter().map(|f| (f.id.as_str(), f.at, f.chat_id.as_deref())).collect::<Vec<_>>(), [("made", 5, Some("c"))]);
        assert!(store.made_locally("made/0").unwrap());
        // what was there before is there still, as the person left it
        assert_eq!((all.chats[0].answers[0].id.as_str(), all.marked[0].id.as_str(), all.marked[0].pinned), ("m", "m/6", true));
    }

    #[test]
    fn summary_pages_have_unique_headers_and_no_bodies() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("pages.db")).unwrap();
        store.db().execute_batch("INSERT INTO projects(id,name,icon,colour,created_at,updated_at) VALUES ('p','Garden','cube','green',1,1);
            WITH RECURSIVE seq(i) AS (VALUES(0) UNION ALL SELECT i+1 FROM seq WHERE i<129)
            INSERT INTO files(id,name,kind,mime,text,size) SELECT 'f'||i,'file'||i,'text','text/plain','body',4 FROM seq;
            INSERT INTO project_files SELECT 'p',id,1 FROM files;
            INSERT INTO made_files(file_id,local) SELECT id,1 FROM files;").unwrap();
        let mut ids = std::collections::HashSet::new();
        let mut next = Some(0);
        while let Some(from) = next {
            let page = store.maker_page(from, Some("p"), true).unwrap();
            assert!(page.files.len() <= 64);
            for f in page.files {
                assert!(f.content.is_none() && ids.insert(f.id));
            }
            next = page.next;
        }
        assert_eq!(ids.len(), 130);
        assert_eq!(store.file("f129").unwrap().text.as_deref(), Some("body"));
    }
}
