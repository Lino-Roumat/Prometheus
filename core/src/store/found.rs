//! Words of the other conversations in a project: finding those that may answer a question, and keeping where they
//! are. What fits best is decided in `threads/find.rs`.

use super::{Store, ASKED};
use crate::problem::Result;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use serde_json::json;

/// More than this is not looked at closely: messages with the words in them, conversations that are called so, and
/// what the person said last in each of those.
const MOST: usize = 200;
const NAMED: usize = 4;
const LAST: usize = 8;

/// Some words of a message, by the bytes they begin and end at. A message never changes, but it can be gone.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Spot {
    pub message: String,
    pub from: usize,
    pub to: usize,
}

/// Words of another conversation and where they stand, for the screen.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub chat_id: String,
    pub message_id: String,
    pub title: String,
    pub by_person: bool,
    /// The words.
    pub excerpt: String,
}

/// Which conversations may be looked in.
pub struct Scope<'a> {
    pub project: &'a str,
    /// The chat that asks. Neither its own words are found, nor those it shares with a branch.
    pub but: &'a str,
    /// A model online never reads a chat that a model on this PC wrote in.
    pub online: bool,
}

/// A message of another conversation.
#[derive(Clone, Debug)]
pub struct Said {
    pub message: String,
    /// The message it is a copy of, or itself.
    pub origin: String,
    pub chat: String,
    pub title: String,
    pub by_person: bool,
    /// The question, when this is an answer.
    pub asked: Option<String>,
    pub body: String,
    pub at: i64,
}

const SAID: &str = "m.id, coalesce(m.copy_of, m.id), c.id, c.title, m.role = 'user', CASE m.role WHEN 'user' THEN NULL ELSE q.body END, m.body, m.created_at
    FROM messages m JOIN chats c ON c.id = m.chat_id LEFT JOIN messages q ON q.id = m.parent_id";

/// The words of the other conversations that this chat may be told of.
// A stopped replacement leaves an older line on disk for Bring back. Only the
// path that opens on screen can supply an excerpt, including on prompt replay.
const ACTIVE: &str = "m.id IN (WITH RECURSIVE line(id) AS (
    SELECT c.head UNION SELECT prev.parent_id FROM line JOIN messages prev ON prev.id = line.id
    WHERE prev.chat_id = c.id AND prev.parent_id IS NOT NULL) SELECT id FROM line)";
const MAY: &str = "c.project_id = ?2 AND c.id <> ?3 AND c.archived = 0 AND NOT (?1 AND EXISTS (SELECT 1 FROM messages WHERE chat_id = c.id AND place = 'local'))
    AND coalesce(m.copy_of, m.id) NOT IN (SELECT coalesce(copy_of, id) FROM messages WHERE chat_id = ?3)";

fn read(r: &Row) -> rusqlite::Result<Said> {
    Ok(Said { message: r.get(0)?, origin: r.get(1)?, chat: r.get(2)?, title: r.get(3)?, by_person: r.get(4)?, asked: r.get(5)?, body: r.get(6)?, at: r.get(7)? })
}

pub(super) fn parse(text: Option<String>) -> Vec<Spot> {
    text.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// These words, with the conversations they came from. What was deleted is not among them.
pub(super) fn sources(db: &Connection, spots: &[Spot]) -> Result<Vec<Source>> {
    let mut out: Vec<Source> = vec![];
    let mut q = db.prepare_cached("SELECT c.id, m.id, c.title, m.body, m.role = 'user' FROM messages m JOIN chats c ON c.id = m.chat_id WHERE m.id = ?1")?;
    for s in spots {
        let found = q.query_row([&s.message], |r| {
            let excerpt = r.get::<_, String>(3)?.get(s.from..s.to).unwrap_or_default().to_string();
            Ok(Source { chat_id: r.get(0)?, message_id: r.get(1)?, title: r.get(2)?, by_person: r.get(4)?, excerpt })
        }).optional()?;
        out.extend(found);
    }
    Ok(out)
}

impl Store {
    /// "Look in the other conversations" is on unless it was turned off.
    pub fn looks_across(&self) -> Result<bool> {
        Ok(self.setting("lookAcross")? != Some(json!(false)))
    }

    /// What the person said and what was answered in the other conversations with any of these words in it, best first,
    /// then what the person said in those that have such a word in their name. And how many messages there are in all.
    /// `query` is in the language of the index.
    pub fn said_elsewhere(&self, scope: &Scope, query: &str) -> Result<(usize, Vec<Said>)> {
        let db = self.db();
        let all: i64 = db.query_row("SELECT count(*) FROM messages m JOIN chats c ON c.id = m.chat_id WHERE c.project_id = ?1 AND c.id <> ?2 AND m.body <> ''", [scope.project, scope.but], |r| r.get(0))?;
        // an answer that looked into what Prometheus remembers can quote what the person deleted since, see prompt.rs
        let mut with_words = db.prepare_cached(&format!(
            "SELECT {SAID} JOIN words w ON w.message_id = m.id WHERE words MATCH ?5 AND {MAY} AND {ACTIVE}
               AND (m.role = 'user' AND (m.written_by IS NULL OR m.written_by = ?4)
                 OR m.role = 'assistant' AND m.state = 'done' AND NOT EXISTS (SELECT 1 FROM steps s WHERE s.message_id = m.id AND json_extract(s.shown, '$.what') = 'memory'))
             ORDER BY w.rank LIMIT ?6"
        ))?;
        let mut found: Vec<Said> = with_words.query_map(params![scope.online, scope.project, scope.but, ASKED, query, MOST as i64], read)?.collect::<rusqlite::Result<_>>()?;
        let named: Vec<String> = db
            .prepare_cached("SELECT c.id FROM words w JOIN chats c ON c.id = w.chat_id WHERE words MATCH ?1 AND w.message_id = '' AND c.project_id = ?2 ORDER BY w.rank LIMIT ?3")?
            .query_map(params![query, scope.project, NAMED as i64], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        let mut last = db.prepare_cached(&format!(
            "SELECT {SAID} WHERE {MAY} AND {ACTIVE} AND c.id = ?5 AND m.role = 'user' AND (m.written_by IS NULL OR m.written_by = ?4) ORDER BY m.created_at DESC, m.rowid DESC LIMIT ?6"
        ))?;
        for chat in named {
            found.extend(last.query_map(params![scope.online, scope.project, scope.but, ASKED, chat, LAST as i64], read)?.collect::<rusqlite::Result<Vec<_>>>()?);
        }
        Ok((all as usize, found))
    }

    /// Recent original statements for a decision lookup. Keep only offsets in the answer,
    /// so deletion, archiving and model access are checked again on every replay.
    pub fn statements(&self, scope: &Scope, query: &str) -> Result<Vec<Said>> {
        let db = self.db();
        let mut q = db.prepare_cached(&format!(
            "SELECT {SAID} JOIN words w ON w.message_id = m.id WHERE words MATCH ?5 AND {MAY} AND {ACTIVE}
             AND m.role = 'user' AND (m.written_by IS NULL OR m.written_by = ?4)
             AND m.copy_of IS NULL AND length(m.body) <= 4096
             ORDER BY m.created_at DESC, m.rowid DESC LIMIT 64"
        ))?;
        let rows = q.query_map(params![scope.online, scope.project, scope.but, ASKED, query], read)?.collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// A message whose words went along with a question of this project before. None when it may not go again: it was
    /// deleted, its chat has left the project, or a model on this PC wrote there since.
    pub fn said_at(&self, spot: &Spot, project: &str, online: bool) -> Result<Option<Said>> {
        let sql = format!("SELECT {SAID} WHERE m.id = ?2 AND {ACTIVE} AND c.project_id = ?3 AND c.archived = 0 AND NOT (?1 AND EXISTS (SELECT 1 FROM messages WHERE chat_id = c.id AND place = 'local'))");
        Ok(self.db().prepare_cached(&sql)?.query_row(params![online, spot.message, project], read).optional()?)
    }

    pub fn set_found(&self, answer: &str, spots: &[Spot]) -> Result<()> {
        let text = (!spots.is_empty()).then(|| serde_json::to_string(spots)).transpose()?;
        self.db().execute("UPDATE messages SET found = ?2 WHERE id = ?1", params![answer, text])?;
        Ok(())
    }
}
