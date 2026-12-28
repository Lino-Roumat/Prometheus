//! A question that Prometheus answers by itself, without a model: a game to begin with, or numbers set with sliders.

use super::messages::{insert_question, set_head};
use super::{new_id, now, search, NewQuestion, Store};
use crate::problem::Result;
use rusqlite::params;

/// Where it goes.
pub enum Goes<'a> {
    /// A chat that is there.
    Into(&'a str),
    /// A new one, for this model from then on.
    New { title: &'a str, project: Option<&'a str>, model: Option<&'a str>, effort: &'a str },
}

impl Store {
    /// Saves both, the answer already done. Returns the chat.
    pub fn ready(&self, goes: &Goes, q: &NewQuestion, said: &str) -> Result<String> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let (chat, head) = match goes {
            Goes::Into(chat) => (chat.to_string(), tx.query_row("SELECT head FROM chats WHERE id = ?1", [chat], |r| r.get::<_, Option<String>>(0))?),
            Goes::New { title, project, model, effort } => {
                let id = new_id();
                tx.execute(
                    "INSERT INTO chats (id, title, named, model, effort, created_at, updated_at, project_id) VALUES (?1, ?2, 1, ?3, ?4, ?5, ?5, ?6)",
                    params![id, title, model, effort, now(), project],
                )?;
                search::index_title(&tx, &id, title)?;
                (id, None)
            }
        };
        let question = insert_question(&tx, &chat, head.as_deref(), q)?;
        let answer = new_id();
        // no model wrote it, so it has none, and it may go to any of them
        tx.execute(
            "INSERT INTO messages (id, chat_id, parent_id, role, body, state, total_ms, created_at) VALUES (?1, ?2, ?3, 'assistant', ?4, 'done', 0, ?5)",
            params![answer, chat, question, said, now()],
        )?;
        tx.execute("UPDATE chats SET archived = 0 WHERE id = ?1", [&chat])?;
        search::index_message(&tx, &answer)?;
        set_head(&tx, &chat, &answer)?;
        tx.commit()?;
        Ok(chat)
    }
}
