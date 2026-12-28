use super::{new_id, Store};
use crate::problem::Result;
use base64::{engine::general_purpose::STANDARD, Engine};
use rusqlite::params;

impl Store {
    /// Keeps pictures of a game with the answer that made it, and returns their names.
    pub fn add_shots(&self, message_id: &str, pictures: &[Vec<u8>]) -> Result<Vec<String>> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let mut out = vec![];
        for data in pictures {
            let id = new_id();
            tx.execute("INSERT INTO shots (id, message_id, data) VALUES (?1, ?2, ?3)", params![id, message_id, data])?;
            out.push(id);
        }
        tx.commit()?;
        Ok(out)
    }

    pub fn shot(&self, id: &str) -> Result<Vec<u8>> {
        Ok(self.db().query_row("SELECT data FROM shots WHERE id = ?1 LIMIT 1", [id], |r| r.get(0))?)
    }

    /// The same as a `data:` address the interface can show.
    pub fn shot_shown(&self, id: &str) -> Result<String> {
        Ok(format!("data:image/jpeg;base64,{}", STANDARD.encode(self.shot(id)?)))
    }
}
