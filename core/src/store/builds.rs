//! Where a chat builds, and the files of that folder as versions of what was made in the chat, see `core/src/build`.

use super::{creations::known, links, Store, Version};
use crate::problem::Result;
use rusqlite::{params, OptionalExtension};

/// Stands in the id of a creation between its answer and its path in the folder.
const MARK: &str = "/folder/";

/// The folder a chat works in.
#[derive(Clone, Debug, PartialEq)]
pub struct Works {
    pub folder: String,
    /// The chat Prometheus made it for. None when it is the one of the project.
    pub chat: Option<String>,
}

/// A file of a build, as it was kept last.
pub struct Built {
    /// Where it lies in the folder.
    pub path: String,
    pub last: Version,
    /// It is not in the folder any more, or the person put it away.
    pub deleted: bool,
}

/// The id of a file in the folder of a chat. `answer` wrote it first.
pub fn built_id(answer: &str, path: &str) -> String {
    format!("{answer}{MARK}{path}")
}

/// Where a creation lies in the folder of its chat. None for one that only stands in an answer.
pub fn built_path(creation: &str) -> Option<&str> {
    creation.split_once(MARK).map(|(_, path)| path)
}

impl Store {
    /// The folder of the chat itself, or of the one that gave it a part of the work, or that of the project.
    pub fn works_in(&self, chat: &str) -> Result<Option<Works>> {
        let own = "WITH RECURSIVE up (id, depth) AS (
              SELECT ?1, 0 UNION SELECT j.main_id, depth + 1 FROM up JOIN jobs j ON j.thread_id = up.id AND j.began = 1 WHERE depth < 5)
            SELECT c.folder, c.id FROM up JOIN chats c ON c.id = up.id WHERE c.folder IS NOT NULL ORDER BY depth LIMIT 1";
        let db = self.db();
        if let Some(own) = db.prepare_cached(own)?.query_row([chat], |r| Ok(Works { folder: r.get(0)?, chat: Some(r.get(1)?) })).optional()? {
            return Ok(Some(own));
        }
        let project = "SELECT p.folder FROM chats c JOIN projects p ON p.id = c.project_id WHERE c.id = ?1 AND p.folder IS NOT NULL";
        let project = db.prepare_cached(project)?.query_row([chat], |r| Ok(Works { folder: r.get(0)?, chat: None })).optional()?;
        Ok(project)
    }

    /// A chat build is an automatic copy of conversation content, unlike a linked project folder.
    pub(crate) fn private_build(&self, owner: &str) -> Result<bool> {
        let sql = "SELECT EXISTS (SELECT 1 FROM messages m JOIN message_files x ON x.message_id = m.id
                   JOIN links l ON l.file_id = x.file_id WHERE m.chat_id = ?1 AND l.act = 'changed'
                   AND instr(l.creation_id, ?2) AND (l.local OR m.place = 'local'))
                   OR EXISTS (SELECT 1 FROM messages m JOIN links l ON l.answer_id = m.id
                   WHERE m.chat_id = ?1 AND l.act = 'changed' AND l.local AND instr(l.creation_id, ?2))";
        Ok(self.db().query_row(sql, params![owner, MARK], |r| r.get(0))?)
    }

    pub fn set_chat_folder(&self, chat: &str, folder: Option<&str>) -> Result<()> {
        self.db().execute("UPDATE chats SET folder = ?2 WHERE id = ?1", params![chat, folder])?;
        Ok(())
    }

    /// A project or a chat works there.
    pub fn uses_folder(&self, folder: &str) -> Result<bool> {
        Ok(self.db().query_row("SELECT EXISTS (SELECT 1 FROM projects WHERE folder = ?1) OR EXISTS (SELECT 1 FROM chats WHERE folder = ?1)", [folder], |r| r.get(0))?)
    }

    /// Every file of the build of this chat, as it was kept last.
    pub fn built(&self, chat: &str) -> Result<Vec<Built>> {
        let mut out: Vec<Built> = vec![];
        let db = self.db();
        for last in links::versions(&db, chat)? {
            let Some(path) = built_path(&last.creation).map(String::from) else { continue };
            match out.iter_mut().find(|b| b.path == path) {
                Some(b) => b.last = last,
                None => out.push(Built { path, last, deleted: false }),
            }
        }
        for b in &mut out {
            b.deleted = db.prepare_cached("SELECT deleted FROM creations WHERE id = ?1")?.query_row([&b.last.creation], |r| r.get(0)).optional()?.unwrap_or(false);
        }
        Ok(out)
    }

    /// A file of a build is gone from its folder, or there again. What the person saved in it stays.
    pub fn put_away(&self, creation: &str, gone: bool) -> Result<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        known(&tx, creation)?;
        tx.execute("UPDATE creations SET deleted = ?2 WHERE id = ?1", params![creation, gone])?;
        tx.commit()?;
        Ok(())
    }

    /// The versions of a build that came with this answer.
    pub fn built_by(&self, message: &str) -> Result<Vec<String>> {
        let sql = "SELECT l.file_id FROM message_files x JOIN links l ON l.file_id = x.file_id WHERE x.message_id = ?1 AND l.act = 'changed' AND instr(l.creation_id, ?2)";
        Ok(self.db().prepare_cached(sql)?.query_map([message, MARK], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
    }

    /// The creation a version belongs to, and what it says.
    pub fn version_says(&self, file: &str) -> Result<(String, String)> {
        Ok(self.db().query_row("SELECT l.creation_id, f.text FROM links l JOIN files f ON f.id = l.file_id WHERE l.file_id = ?1", [file], |r| Ok((r.get(0)?, r.get(1)?)))?)
    }

    /// What a creation says in its newest version, when it has any besides the answer it was made in.
    pub fn newest_words(&self, creation: &str) -> Result<Option<String>> {
        let sql = "SELECT f.text FROM links l JOIN files f ON f.id = l.file_id WHERE l.creation_id = ?1 AND l.act = 'changed' ORDER BY l.created_at DESC LIMIT 1";
        Ok(self.db().query_row(sql, [creation], |r| r.get(0)).optional()?)
    }

    /// It gave a part of its work to another chat.
    pub fn gave_work(&self, chat: &str) -> Result<bool> {
        Ok(self.db().query_row("SELECT EXISTS (SELECT 1 FROM jobs WHERE main_id = ?1 AND began = 1)", [chat], |r| r.get(0))?)
    }

    pub fn building_chats(&self) -> Result<Vec<String>> {
        Ok(self.db().prepare("SELECT id FROM chats WHERE folder IS NOT NULL")?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
    }

    /// The versions a chat shows: all but those of files that are gone from its folder.
    pub fn shown_versions(&self, chat: &str) -> Result<Vec<Version>> {
        let gone: Vec<String> = self.built(chat)?.into_iter().filter(|b| b.deleted).map(|b| b.last.creation).collect();
        Ok(self.versions(chat)?.into_iter().filter(|v| !gone.contains(&v.creation)).collect())
    }

    /// The folders of the chats in a project, without its own.
    pub fn folders_in(&self, project: &str) -> Result<Vec<String>> {
        Ok(self.db().prepare_cached("SELECT folder FROM chats WHERE project_id = ?1 AND folder IS NOT NULL")?.query_map([project], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
    }

    /// The newest answer of a chat, which holds what the person changes by hand.
    pub fn last_answer(&self, chat: &str) -> Result<Option<String>> {
        Ok(self.db().query_row("SELECT m.id FROM chats c JOIN messages m ON m.id = c.head WHERE c.id = ?1 AND m.role = 'assistant'", [chat], |r| r.get(0)).optional()?)
    }
}
