use super::Store;
use crate::problem::Result;
use rusqlite::{params, OptionalExtension};
use serde_json::{Map, Value};

impl Store {
    /// The person's own choices. What the app remembers for itself is left out.
    pub fn settings(&self) -> Result<Value> {
        let db = self.db();
        let mut q = db.prepare("SELECT key, value FROM settings WHERE key <> 'back' AND key NOT GLOB ?1")?;
        let mut out = Map::new();
        for row in q.query_map([format!("{}*", super::PRIVATE)], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
            let (k, v) = row?;
            out.insert(k, serde_json::from_str(&v)?);
        }
        Ok(Value::Object(out))
    }

    pub fn setting(&self, key: &str) -> Result<Option<Value>> {
        let text: Option<String> = self.db().query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0)).optional()?;
        Ok(match text {
            Some(t) => Some(serde_json::from_str(&t)?),
            None => None,
        })
    }

    /// Only one chat can claim the reviewed attempt, even if both approvals were open.
    pub(crate) fn claim_setting(&self, key: &str, prior: Option<&Value>, value: &Value) -> Result<bool> {
        let db = self.db();
        let count = match prior {
            Some(old) => db.execute("UPDATE settings SET value = ?3 WHERE key = ?1 AND value = ?2",
                params![key, old.to_string(), value.to_string()])?,
            None => db.execute("INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO NOTHING",
                params![key, value.to_string()])?,
        };
        Ok(count == 1)
    }

    pub(crate) fn clear_if_same(&self, key: &str, expected: &Value) -> Result<bool> {
        Ok(self.db().execute("DELETE FROM settings WHERE key = ?1 AND value = ?2",
            params![key, serde_json::to_string(expected)?])? == 1)
    }

    pub fn drop_setting(&self, key: &str) -> Result<()> {
        self.db().execute("DELETE FROM settings WHERE key = ?1", [key])?;
        Ok(())
    }

    pub fn set_setting(&self, key: &str, value: &Value) -> Result<()> {
        self.db().execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            params![key, value.to_string()],
        )?;
        Ok(())
    }
}
