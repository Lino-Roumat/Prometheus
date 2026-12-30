//! Test recovery only in an empty, disposable profile. No update, model or agent is started.
use super::{copies, install, prepare, today};
use crate::problem::{Problem, Result};
use crate::store::{now, Store, ZIP};
use crate::App;
use rusqlite::{Connection, OpenFlags};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::sync::Arc;

pub(super) fn manual(path: &Path) -> bool {
    path.file_stem().is_some_and(|n| n.to_string_lossy().ends_with("-manual"))
}

/// What was there before the person went back to an earlier copy, see back.rs.
pub(super) fn left(path: &Path) -> bool {
    path.file_stem().is_some_and(|n| n.to_string_lossy().ends_with("-back"))
}

/// Only the person removes these.
pub(super) fn stays(path: &Path) -> bool {
    manual(path) || left(path)
}

fn name(path: &Path) -> &str {
    path.file_name().and_then(|n| n.to_str()).unwrap_or_default()
}

pub(super) fn entry(path: &Path) -> Value {
    let kind = if manual(path) { "manual" } else if left(path) { "back" } else if name(path).contains('T') { "update" } else { "daily" };
    json!({"name":name(path),"kind":kind,"bytes":path.metadata().ok().map(|m| m.len())})
}

fn unavailable() -> Problem { Problem::new("copy_unavailable") }

impl App {
    // Desktop shell only. The screen selects a name from this list, never a path.
    pub fn saved_copies(&self) -> Value {
        Value::Array(copies(&self.copies_dir).iter().rev().map(|p| entry(p)).collect())
    }

    /// None makes a new copy. Only a successful test leaves it in the copies folder.
    pub async fn check_copy(&self, selected: Option<String>) -> Result<Value> {
        let (live, dir) = (self.store.clone(), self.copies_dir.clone());
        let manual = selected.is_none();
        let external = self.external.clone();
        tokio::task::spawn_blocking(move || {
            let result = drill(live, &dir, selected)?;
            if manual {
                if let Some(name) = result["copy"]["name"].as_str() {
                    external.queue(dir.join(name));
                }
            }
            Ok(result)
        }).await.map_err(|_| unavailable())?
    }
}

pub(super) fn drill(live: Arc<Store>, dir: &Path, selected: Option<String>) -> Result<Value> {
    fs::create_dir_all(dir)?;
    let work = tempfile::tempdir_in(dir)?;
    let fresh = tempfile::NamedTempFile::new_in(work.path())?.into_temp_path();
    let target = format!("prometheus-{}T{}-manual.db", today(), now());
    let source = if let Some(key) = &selected {
        copies(dir).into_iter().find(|p| name(p) == key).ok_or_else(unavailable)?
    } else {
        super::order::write(dir, &target, &fresh, |path| live.copy_to(path))?;
        fresh.to_path_buf()
    };
    let staged = work.path().join("staged.db");
    let before = prepare(&source, &staged)?;
    let restored = recover(&staged, work.path())?;
    let mut report = summary(&restored, &live, dir.parent().ok_or_else(unavailable)?, before)?;
    let path = if selected.is_none() {
        let to = dir.join(target);
        // Never overwrite another backup, even on a simultaneous click.
        fresh.persist_noclobber(&to).map_err(|e| e.error)?;
        to
    } else { source };
    report["copy"] = entry(&path);
    Ok(report)
}

pub(super) fn recover(staged: &Path, work: &Path) -> Result<std::path::PathBuf> {
    let restored = work.join("prometheus.db");
    drop(install(&restored, staged)?);
    Store::verify(&restored)?;
    Ok(restored)
}

pub(super) fn summary(restored: &Path, live: &Store, data: &Path, before: i64) -> Result<Value> {
    let mut result = report(restored, live, data)?;
    result["omitted"] = json!(before.saturating_sub(result["messages"].as_i64().unwrap_or(before)).max(0));
    Ok(result)
}

fn status(path: &Path, directory: bool) -> &'static str {
    match fs::symlink_metadata(path) {
        Ok(m) if (directory && m.is_dir()) || (!directory && m.is_file() && m.len() > 0) => "present",
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => "missing",
        _ => "unknown",
    }
}

fn report(restored: &Path, live: &Store, data: &Path) -> Result<Value> {
    let db = Connection::open_with_flags(restored, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let count = |table: &str| db.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get::<_, i64>(0));
    // No contents, memory, or setting values are returned to the screen.
    let mut included = vec![];
    let mut outside = vec![];
    let mut folders = db.prepare("SELECT id, name, folder FROM projects WHERE folder IS NOT NULL ORDER BY name")?;
    let mut rows = folders.query([])?;
    while let Some(row) = rows.next()? {
        let id: String = row.get(0)?;
        let folder: String = row.get(2)?;
        // A stored path alone cannot authorize probing arbitrary locations or network shares.
        let check = if Path::new(&folder).is_absolute() && !folder.replace('\\', "/").starts_with("//")
            && live.project(&id).is_ok_and(|p| p.folder.as_deref() == Some(&folder)) {
            status(Path::new(&folder), true)
        } else { "unknown" };
        outside.push(json!({"kind":"folder", "owner":row.get::<_,String>(1)?, "name":folder, "status":check}));
    }
    let mut files = db.prepare(
        "SELECT f.id, f.name, f.mime, p.name, (SELECT count(*) FROM file_versions v WHERE v.file_id=f.id)
         FROM files f LEFT JOIN project_files pf ON f.id=pf.file_id LEFT JOIN projects p ON p.id=pf.project_id
         WHERE pf.file_id IS NOT NULL OR f.mime=?1 ORDER BY p.name, f.name"
    )?;
    let mut rows = files.query([ZIP])?;
    while let Some(row) = rows.next()? {
        let (id, name, mime): (String, String, String) = (row.get(0)?, row.get(1)?, row.get(2)?);
        let owner: Option<String> = row.get(3)?;
        let extracted = mime == ZIP || crate::store::extracted(&mime);
        if owner.is_some() {
            included.push(json!({"name":name,"owner":owner,"extracted":extracted,"versions":row.get::<_,i64>(4)?}));
        }
        if mime == ZIP {
            let check = if uuid::Uuid::parse_str(&id).is_ok() {
                status(&data.join("zips").join(format!("{id}.zip")), false)
            } else { "unknown" };
            outside.push(json!({"kind":"zip","name":name,"owner":owner,"status":check}));
        }
    }
    Ok(json!({
        "chats":count("chats")?, "messages":count("messages")?, "projects":count("projects")?, "files":count("files")?,
        "versions":count("file_versions")?, "saved":count("kept")? + count("file_kept")?,
        "included":included,"outside":outside,
    }))
}
