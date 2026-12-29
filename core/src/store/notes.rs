//! What a chat tells others in its project. The words go along with the next question there, or reach an answer that is
//! being written. See `threads/tell.rs`.

use super::{new_id, now, Store};
use crate::problem::Result;
use rusqlite::{params, Connection, Row};
use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    /// The chat that told it, and the answer in which it did.
    pub chat_id: String,
    pub message_id: String,
    pub title: String,
    pub words: String,
    pub created_at: i64,
    /// A model on this PC wrote it.
    #[serde(skip)]
    pub local: bool,
}

/// A chat that has left the project is not told any more.
const NOTES: &str = "SELECT g.id, m.id, g.title, n.words, n.created_at, m.place IS 'local', n.id
    FROM notes n JOIN messages m ON m.id = n.message_id JOIN chats g ON g.id = m.chat_id JOIN chats c ON c.id = n.chat_id
    WHERE g.project_id = c.project_id";

fn read(r: &Row) -> rusqlite::Result<Note> {
    Ok(Note { chat_id: r.get(0)?, message_id: r.get(1)?, title: r.get(2)?, words: r.get(3)?, created_at: r.get(4)?, local: r.get(5)? })
}

/// What went along with a question, oldest first.
pub(super) fn of_question(db: &Connection, question: &str) -> Result<Vec<Note>> {
    let mut q = db.prepare_cached(&format!("{NOTES} AND n.heard = ?1 ORDER BY n.rowid"))?;
    let all = q.query_map([question], read)?.collect::<rusqlite::Result<_>>()?;
    Ok(all)
}

impl Store {
    /// The answer `by` tells these chats something.
    pub fn tell(&self, chats: &[String], by: &str, words: &str, urgent: bool) -> Result<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        for chat in chats {
            tx.execute("INSERT INTO notes (id, chat_id, message_id, words, urgent, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)", params![new_id(), chat, by, words, urgent, now()])?;
        }
        Ok(tx.commit()?)
    }

    /// Whether another chat told it something while this answer was being written.
    pub fn heard_since(&self, answer: &str) -> Result<bool> {
        let sql = "SELECT EXISTS (SELECT 1 FROM notes n JOIN messages a ON a.parent_id = n.heard WHERE a.id = ?1 AND n.urgent AND n.created_at >= a.created_at)";
        Ok(self.db().query_row(sql, [answer], |r| r.get(0))?)
    }

    /// What this chat was told and has not heard yet. From now on it belongs to the question of this answer. A model
    /// online doesn't hear what one on this PC said, so that stays for another time.
    pub fn hear(&self, answer: &str, online: bool, urgent: bool) -> Result<Vec<Note>> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let all: Vec<(String, Note)> = tx
            .prepare_cached(&format!("{NOTES} AND n.heard IS NULL AND n.chat_id = (SELECT chat_id FROM messages WHERE id = ?1) AND n.urgent >= ?3 AND NOT (?2 AND m.place IS 'local') ORDER BY n.rowid"))?
            .query_map(params![answer, online, urgent], |r| Ok((r.get(6)?, read(r)?)))?
            .collect::<rusqlite::Result<_>>()?;
        for (id, _) in &all {
            tx.execute("UPDATE notes SET heard = (SELECT parent_id FROM messages WHERE id = ?2) WHERE id = ?1", [id, answer])?;
        }
        tx.commit()?;
        Ok(all.into_iter().map(|(_, n)| n).collect())
    }
}
