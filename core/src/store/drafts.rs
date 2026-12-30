//! Private PC words and references to local files. One row per composer, never returned by settings or export.
use super::{files, Store, PRIVATE};
use crate::problem::Result;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn key(id: &str) -> String { format!("{PRIVATE}draft:{id}") }

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Draft {
    words: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    remaining: Vec<String>,
    /// While waiting for acceptance, keep the full input AND what would remain on success.
    #[serde(skip_serializing_if = "Option::is_none")]
    after: Option<String>,
    #[serde(default, skip_serializing)]
    begin: bool,
}

fn exists(db: &Connection, id: &str) -> Result<bool> {
    if id == "new" { return Ok(true); }
    let sql = if id.starts_with("new:") {
        "SELECT EXISTS(SELECT 1 FROM projects WHERE id = ?1)"
    } else {
        "SELECT EXISTS(SELECT 1 FROM chats WHERE id = ?1 UNION ALL SELECT 1 FROM projects WHERE id = ?1)"
    };
    Ok(db.query_row(sql, [id.strip_prefix("new:").unwrap_or(id)], |r| r.get(0))?)
}

fn read(db: &Connection, id: &str) -> Result<Option<Draft>> {
    let v: Option<String> = db.query_row("SELECT value FROM settings WHERE key = ?1", [key(id)], |r| r.get(0)).optional()?;
    Ok(v.map(|s| serde_json::from_str(&s)).transpose()?)
}

pub(super) fn remove(db: &Connection, id: &str) -> Result<()> {
    db.execute("DELETE FROM settings WHERE key = ?1", [key(id)])?;
    Ok(())
}

fn write(db: &Connection, id: &str, draft: &Draft) -> Result<()> {
    if draft.words.is_empty() && draft.ids.is_empty() && draft.after.is_none() {
        return remove(db, id);
    }
    if exists(db, id)? {
        db.execute("INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key(id), serde_json::to_string(draft)?])?;
    }
    Ok(())
}

/// In the transaction that accepts the message. A later edit arriving before the
/// screen hears the reply must not put the submitted words back.
pub(super) fn accept(db: &Connection, id: &str, chat: &str) -> Result<()> {
    let Some(Draft { after: Some(words), remaining, .. }) = read(db, id)? else { return Ok(()) };
    remove(db, id)?;
    let target = if id != chat && read(db, chat)?.is_some() { id } else { chat };
    db.execute("INSERT OR REPLACE INTO temp.draft_delivery VALUES (?1, ?2)", [id, target])?;
    if !words.is_empty() || !remaining.is_empty() {
        write(db, target, &Draft { words, ids: remaining, ..Draft::default() })?;
    }
    Ok(())
}

impl Store {
    pub(crate) fn save_drafts(&self, changes: BTreeMap<String, Draft>) -> Result<()> {
        let mut db = self.db();
        let tx = db.transaction()?;
        for (id, d) in changes {
            if d.after.is_some() && !d.begin && read(&tx, &id)?.and_then(|old| old.after).is_none() {
                let target: Option<String> = tx.query_row("SELECT target FROM temp.draft_delivery WHERE source = ?1",
                    [&id], |r| r.get(0)).optional()?;
                if let Some(target) = target {
                    write(&tx, &target, &Draft { words: d.after.unwrap_or_default(), ids: d.remaining, ..Draft::default() })?;
                }
                continue;
            }
            tx.execute("DELETE FROM temp.draft_delivery WHERE source = ?1 OR target = ?1", [&id])?;
            if id == "new" {
                tx.execute("DELETE FROM settings WHERE key = ?1 AND value <> ?2",
                    params![format!("{PRIVATE}repo_request"), serde_json::to_string(d.words.trim())?])?;
            }
            write(&tx, &id, &d)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// The acknowledged restart snapshot also covers edits made just before an update.
    /// Import it once, atomically, before the screen clears the return location.
    pub(crate) fn desktop_drafts(&self) -> Result<Value> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let prefix = key("");
        let mut words = BTreeMap::new();
        let mut attachments = BTreeMap::new();
        let saved: Option<String> = tx.query_row("SELECT value FROM settings WHERE key = 'back'", [], |r| r.get(0)).optional()?;
        let back: Value = saved.map(|s| serde_json::from_str(&s)).transpose()?.unwrap_or(Value::Null);
        if let Some(snapshot) = back["words"].as_object() {
            // An acknowledged update is authoritative for text. Never drop file-only drafts.
            tx.execute("DELETE FROM settings WHERE key GLOB ?1 AND coalesce(json_array_length(value,'$.ids'),0)=0", [format!("{prefix}*")])?;
            tx.execute("UPDATE settings SET value=json_remove(json_set(value,'$.words',''),'$.after','$.remaining') WHERE key GLOB ?1", [format!("{prefix}*")])?;
            for (id, w) in snapshot {
                if let Some(text) = w.as_str() {
                    let mut d = read(&tx, id)?.unwrap_or_default();
                    d.words = text.to_owned();
                    write(&tx, id, &d)?;
                }
            }
            tx.execute("DELETE FROM settings WHERE key = 'back'", [])?;
        }
        // until 1.43 the page of a project had a box for its main chat, and what was typed there is under the project
        let old: Vec<String> = tx.prepare("SELECT id FROM projects WHERE ?1 || id IN (SELECT key FROM settings)")?
            .query_map([&prefix], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        for project in old {
            let new = format!("new:{project}");
            let pair = [read(&tx, &project)?, read(&tx, &new)?];
            let ids = pair.iter().flatten().flat_map(|d| d.ids.clone()).collect();
            let both: Vec<String> = pair.into_iter().flatten().map(|d| d.words).filter(|w| !w.is_empty()).collect();
            remove(&tx, &project)?;
            write(&tx, &new, &Draft { words: both.join("\n\n"), ids, ..Draft::default() })?;
        }
        {
            let mut rows = tx.prepare("SELECT key, value FROM settings WHERE key GLOB ?1")?;
            let mut rows = rows.query([format!("{prefix}*")])?;
            while let Some(row) = rows.next()? {
                let k: String = row.get(0)?;
                let draft: Draft = serde_json::from_str(&row.get::<_, String>(1)?)?;
                if !draft.ids.is_empty() {
                    attachments.insert(k[prefix.len()..].to_string(), files::of_draft(&tx, &draft.ids)?);
                }
                if !draft.words.is_empty() {
                    words.insert(k[prefix.len()..].to_string(), draft.words);
                }
            }
        }
        tx.commit()?;
        Ok(json!({ "words": words, "files": attachments, "back": back }))
    }
}
