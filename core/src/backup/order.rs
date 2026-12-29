//! Record order at local capture, never on a later transfer. A lost ledger
//! starts a new sequence, so unrelated counters cannot silently compare.
use crate::problem::Result;
use crate::store::{new_id, now};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::SystemTime;
use tempfile::NamedTempFile;

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Capture {
    epoch: String,
    number: u64,
    pub time: i64,
    modified: SystemTime,
    bytes: u64,
}

impl Capture {
    pub fn newer(&self, old: &Self) -> Option<bool> {
        (self.epoch == old.epoch).then_some(self.number > old.number)
    }
}

#[derive(Serialize, Deserialize)]
struct Ledger {
    epoch: String,
    number: u64,
    files: BTreeMap<String, Capture>,
}

fn read(dir: &Path) -> Result<Ledger> {
    Ok(serde_json::from_slice(&fs::read(dir.join("capture-order.json"))?)?)
}

// Only local snapshot writers share this lock. No external I/O or live
// conversation holds it. Record the temporary file before its atomic rename.
pub(super) fn write(dir: &Path, name: &str, part: &Path, copy: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    static WRITER: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = WRITER.lock().unwrap_or_else(|e| e.into_inner());
    copy(part)?;
    // An unavailable ledger must never prevent local recovery or rotation.
    let _ = record(dir, name, part);
    Ok(())
}

fn record(dir: &Path, name: &str, part: &Path) -> Result<()> {
    let mut book = read(dir).unwrap_or_else(|_| Ledger { epoch: new_id(), number: 0, files: BTreeMap::new() });
    let meta = part.metadata()?;
    book.number = book.number.saturating_add(1);
    book.files.retain(|key, _| dir.join(key).try_exists().unwrap_or(true));
    book.files.insert(name.into(), Capture {
        epoch: book.epoch.clone(), number: book.number, time: now(), modified: meta.modified()?, bytes: meta.len(),
    });
    let mut temp = NamedTempFile::new_in(dir)?;
    serde_json::to_writer(&mut temp, &book)?;
    temp.as_file().sync_all()?;
    temp.persist(dir.join("capture-order.json")).map_err(|e| e.error)?;
    Ok(())
}

pub(super) fn of(path: &Path) -> Option<Capture> {
    let mut book = read(path.parent()?).ok()?;
    let capture = book.files.remove(path.file_name()?.to_str()?)?;
    let meta = path.symlink_metadata().ok()?;
    (meta.is_file() && meta.len() == capture.bytes && meta.modified().ok()? == capture.modified).then_some(capture)
}
