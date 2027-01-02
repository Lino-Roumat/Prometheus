//! The one place that reads and writes saved data. Each public function is one complete change:
//! either all of it is saved or none of it.

mod builds;
mod changes;
mod chats;
mod creations;
mod drafts;
mod files;
mod found;
mod gone;
mod import;
mod links;
mod made;
mod memory;
mod messages;
mod notes;
mod projects;
mod ready;
mod search;
mod services;
mod settings;
mod shots;
mod skills;
mod steps;
mod threads;
mod usage;
mod versions;
mod zipped;

pub use builds::{built_id, built_path, Built, Works};
pub use chats::{Chat, ChatChange, NewChat};
pub use creations::CreationMark;
pub(crate) use files::extracted;
pub use files::{FileInfo, NewFile, StoredFile};
pub use found::{Said, Scope};
pub use gone::Gone;
pub use links::{Act, Copy, Link, Version};
pub use memory::{Fact, Kind, Lesson, Memory, MemoryStep};
pub use messages::{FilesLeft, Finish, Message, NewAnswer, NewQuestion, State};
pub use usage::Usage;
#[cfg(test)]
pub use usage::UsageTiming;
pub use ready::Goes;
pub use notes::Note;
pub use projects::{Project, ProjectChange, Pull, Repo};
pub(crate) use search::workspace::Scope as SearchScope;
pub use services::Service;
pub use skills::{Needs, NewSkill, Origin, Skill, SkillChange, SkillUse};
pub use steps::{NewStep, Step, StepState, Used, ALONE};
pub use zipped::ZIP;
pub use threads::{Brought, ANSWERS, ASKED, JOB, QUESTIONS, REPLY, RESULTS};

use crate::problem::{Problem, Result};
use rusqlite::{Connection, OpenFlags};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

/// Each entry upgrades the data by one version. Only ever add to the end.
const UPGRADES: &[&str] = &[include_str!("schema.sql"), include_str!("projects.sql"), include_str!("memory.sql"), include_str!("steps.sql"), include_str!("web.sql"), include_str!("agent.sql"), include_str!("github.sql"), include_str!("usage.sql"), include_str!("creations.sql"), include_str!("threads.sql"), include_str!("archive.sql"), include_str!("files.sql"), include_str!("links.sql"), include_str!("skills.sql"), include_str!("allows.sql"), include_str!("found.sql"), include_str!("notes.sql"), include_str!("shots.sql"), include_str!("catalog.sql"), include_str!("made_files.sql"), include_str!("equal.sql"), include_str!("thoughts.sql"), include_str!("build.sql")];

/// Settings the app keeps for itself, such as the models last seen in a closed app.
pub const PRIVATE: &str = "seen:";

pub struct Store {
    pub(crate) passages: crate::chat::parts::Cache,
    path: PathBuf,
    db: Mutex<Connection>,
}

pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

impl Store {
    pub fn open(path: &Path) -> Result<Store> {
        let existing = path.try_exists()?;
        if existing && path.metadata()?.len() == 0 {
            return Err(Problem::new("damaged"));
        }
        let mut db = Connection::open(path)?;
        db.busy_timeout(std::time::Duration::from_secs(5))?;
        if existing {
            validate(&db)?;
        }
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        db.pragma_update(None, "foreign_keys", true)?;
        upgrade(&mut db)?;
        // Route edits during the short interval between accepting a question and the UI receiving its chat ID.
        db.execute_batch("CREATE TEMP TABLE draft_delivery(source TEXT PRIMARY KEY, target TEXT NOT NULL)")?;
        creations::watch(&db)?;
        let store = Store { passages: Default::default(), path: path.into(), db: Mutex::new(db) };
        store.tidy()?;
        Ok(store)
    }

    /// One consistent view for an export, even if a file changes while we write the archive.
    pub(crate) fn snapshot(&self) -> Result<Store> {
        let db = Connection::open_with_flags(&self.path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        db.execute_batch("BEGIN")?;
        Ok(Store { passages: Default::default(), path: self.path.clone(), db: Mutex::new(db) })
    }

    /// Check the snapshot without migrating it or removing unsent attachments.
    pub(crate) fn verify(path: &Path) -> Result<()> {
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        validate(&db)?;
        if db.prepare("PRAGMA foreign_key_check")?.exists([])? {
            return Err(Problem::new("damaged"));
        }
        Ok(())
    }

    /// Only to read what is in a copy, as it is.
    pub(crate) fn look(path: &Path) -> Result<Store> {
        Ok(Store { passages: Default::default(), path: path.into(), db: Mutex::new(Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?) })
    }

    /// A copy made before an update remembers the version it left. Going back to it is no update that went well.
    pub(crate) fn came_from_a_copy(&self) -> Result<()> {
        self.db().execute("UPDATE settings SET value = json_remove(value, '$.from') WHERE key = 'back' AND json_valid(value)", [])?;
        Ok(())
    }

    pub(crate) fn save_thought_times(&self, id: &str, times: &[(usize, i64)]) -> Result<()> {
        self.db().execute("UPDATE messages SET thought_times = ?2 WHERE id = ?1", (id, serde_json::to_string(times)?))?;
        Ok(())
    }

    fn db(&self) -> MutexGuard<'_, Connection> {
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Runs once at start: answers that were still being written when the app closed keep their text
    /// and are marked, and files outside saved drafts that were attached but never sent are dropped. So are answers that were replaced.
    fn tidy(&self) -> Result<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let cut: Vec<String> = tx
            .prepare("SELECT id FROM messages WHERE state IN ('waiting', 'running')")?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        for id in cut {
            tx.execute("UPDATE messages SET state = 'interrupted' WHERE id = ?1", [&id])?;
            steps::stop(&tx, &id)?;
            search::index_message(&tx, &id)?;
        }
        // Older ZIP imports left Craft links unreadable. The first component of the
        // Craft ID is always its answer. Leave unknown edits as read-only snapshots.
        tx.execute("UPDATE links SET answer_id = substr(creation_id, 1, instr(creation_id || '/', '/') - 1)
            WHERE answer_id IS NULL AND creation_id IS NOT NULL", [])?;
        gone::tidy(&tx)?;
        files::drop_all_unused(&tx)?;
        tx.commit()?;
        Ok(())
    }

    /// Writes a complete, separate copy of everything to `to`.
    pub fn copy_to(&self, to: &Path) -> Result<()> {
        // its own connection, so chats stay usable while a large copy is written
        let db = Connection::open_with_flags(&self.path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        db.busy_timeout(std::time::Duration::from_secs(30))?;
        db.execute("VACUUM INTO ?1", [to.to_string_lossy()])?;
        Ok(())
    }
}

/// A blank SQLite file passes quick_check. Check the version and the tables expected at that
/// version before running migrations. An actual new installation is the only version zero.
fn validate(db: &Connection) -> Result<()> {
    let have: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if have > UPGRADES.len() as i64 {
        return Err(Problem::new("newer_data"));
    }
    let health: String = db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
    if have < 1 || health != "ok" {
        return Err(Problem::new("damaged"));
    }
    let required: [&str; UPGRADES.len()] = [
        "SELECT chats.id, chats.title, messages.body, messages.state, settings.key, files.id, message_files.file_id,
         services.id, chosen_models.model_id, favourites.model, words.body FROM chats, messages, settings, files,
         message_files, services, chosen_models, favourites, words",
        "SELECT chats.project_id, messages.files_left, projects.id, project_files.file_id FROM chats, messages, projects, project_files",
        "SELECT messages.learned, messages.facts_left, memories.id, memory_steps.message_id FROM messages, memories, memory_steps",
        "SELECT message_id, shown FROM steps",
        "SELECT web FROM chats",
        "SELECT projects.folder, changes.task FROM projects, changes",
        "SELECT repo FROM projects",
        "SELECT usage FROM messages",
        "SELECT creations.hidden, kept.value FROM creations, kept",
        "SELECT chats.main, chats.branch_of, messages.copy_of, messages.brings, messages.said, jobs.brought FROM chats, messages, jobs",
        "SELECT chats.archived, projects.archived, creations.deleted FROM chats, projects, creations",
        "SELECT files.changed_at, file_versions.text, file_kept.value FROM files, file_versions, file_kept",
        "SELECT creation_id, chat_id, answer_id, act FROM links",
        "SELECT skills.words, skill_files.data, skill_uses.words, messages.without FROM skills, skill_files, skill_uses, messages",
        "SELECT allows FROM messages",
        "SELECT found FROM messages",
        "SELECT chat_id, message_id, words, urgent, heard FROM notes",
        "SELECT id, message_id, data FROM shots",
        "SELECT catalog_ids.source, catalog.body, document_text.id FROM catalog_ids, catalog, document_text",
        "SELECT file_id, chat_id, local, deleted FROM made_files",
        "SELECT question, began FROM jobs",
        "SELECT thought_times FROM messages",
        "SELECT folder FROM chats",
    ];
    for sql in required.iter().take(have as usize) {
        if let Err(e) = db.prepare(sql) {
            return Err(if e.sqlite_error_code() == Some(rusqlite::ErrorCode::Unknown) {
                Problem::new("damaged").detail(e.to_string())
            } else {
                e.into()
            });
        }
    }
    Ok(())
}

fn upgrade(db: &mut Connection) -> Result<()> {
    let have: usize = db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? as usize;
    if have > UPGRADES.len() {
        // saved by a newer Prometheus: changing it could lose something
        return Err(Problem::new("newer_data"));
    }
    for (n, sql) in UPGRADES.iter().enumerate().skip(have) {
        let tx = db.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (n + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod equal_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reopening_repairs_a_link_left_by_the_old_importer() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("old.db");
        let store = Store::open(&file).unwrap();
        store.db().execute_batch("
            INSERT INTO chats(id,title,effort,head,created_at,updated_at) VALUES('c','Linked','off','m',1,1);
            INSERT INTO messages(id,chat_id,role,state,created_at) VALUES('m','c','user','done',1);
            INSERT INTO files(id,name,kind,mime,size,text) VALUES('f','Page','text','text/plain',4,'kept');
            INSERT INTO message_files VALUES('m','f',0);
            INSERT INTO links(file_id,creation_id,local,act,created_at) VALUES('f','gone/12',1,'brought',0);
        ").unwrap();
        drop(store);
        for _ in 0..2 {
            let store = Store::open(&file).unwrap();
            let versions = store.versions("c").unwrap();
            assert_eq!(versions.len(), 1);
            let v = &versions[0];
            assert_eq!((v.creation.as_str(), v.content.as_str(), v.changed, v.gone), ("gone/12", "kept", false, true));
        }
    }

    #[test]
    fn data_from_the_first_version_is_upgraded_and_kept() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("a.db");
        let old = Connection::open(&file).unwrap();
        old.execute_batch(UPGRADES[0]).unwrap();
        old.execute_batch("PRAGMA user_version = 1; INSERT INTO chats (id, title, effort, created_at, updated_at) VALUES ('c', 'Old chat', 'off', 1, 1);
            INSERT INTO messages (id, chat_id, role, body, state, created_at) VALUES ('m', 'c', 'user', 'I live in Lyon', 'done', 1);").unwrap();
        drop(old);
        let store = Store::open(&file).unwrap();
        let chat = store.chat("c").unwrap();
        assert_eq!((chat.title.as_str(), chat.project_id, chat.web), ("Old chat", None, true));
        assert!(store.projects().unwrap().is_empty());
        assert!(store.unlearned("m").unwrap().is_empty(), "old questions are not searched for facts");
        drop(store);
        assert!(Store::open(&file).is_ok());
    }
}
