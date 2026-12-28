//! Only a desktop folder picker can opt this PC in. A database restored on another
//! machine must never tell it where to send private data.
use super::{inspect, migrate, today};
use crate::problem::{Problem, Result};
use crate::store::{new_id, now};
use crate::App;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::SystemTime;
use tempfile::NamedTempFile;

#[derive(Serialize, Deserialize)]
struct Verified {
    name: String,
    time: i64,
    hash: [u8; 32],
}

#[derive(Serialize, Deserialize, PartialEq)]
struct Fingerprint {
    name: String,
    bytes: u64,
    local: SystemTime,
    remote: SystemTime,
}

#[derive(Serialize, Deserialize)]
struct Destination {
    folder: PathBuf,
    last: Option<Verified>,
    daily: Option<Fingerprint>,
    failed: bool,
}

fn unavailable() -> Problem { Problem::new("second_unavailable") }

fn regular(path: &Path) -> Result<fs::Metadata> {
    let m = path.symlink_metadata()?;
    if !m.is_file() || m.len() == 0 { return Err(unavailable()); }
    Ok(m)
}

fn fingerprint(local: &Path, remote: &Path, name: &str) -> Result<Fingerprint> {
    let from = regular(local)?;
    let to = regular(remote)?;
    if from.len() != to.len() { return Err(unavailable()); }
    Ok(Fingerprint { name: name.into(), bytes: from.len(), local: from.modified()?, remote: to.modified()? })
}

// Bound memory for large workspaces. Read the actual destination back into
// a disposable local profile, and compare before any startup repairs run.
fn transfer(source: &Path, mut out: impl Write) -> Result<[u8; 32]> {
    let expected = regular(source)?.len();
    let mut input = File::open(source)?;
    let mut hash = Sha256::new();
    let mut buf = vec![0; 128 * 1024];
    let mut bytes = 0;
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 { break; }
        bytes += n as u64;
        out.write_all(&buf[..n])?;
        hash.update(&buf[..n]);
    }
    if bytes != expected { return Err(unavailable()); }
    Ok(hash.finalize().into())
}

fn verify(path: &Path, hash: [u8; 32], work: &Path) -> Result<(PathBuf, i64)> {
    let staged = work.join("staged.db");
    if transfer(path, File::create_new(&staged)?)? != hash { return Err(Problem::new("damaged")); }
    let before = migrate(&staged)?;
    Ok((inspect::recover(&staged, work)?, before))
}

impl Destination {
    fn choose(data: &Path, parent: &Path) -> Result<Self> {
        let parent = parent.canonicalize()?;
        let comparable = |path: PathBuf| if cfg!(windows) {
            PathBuf::from(path.to_string_lossy().to_lowercase())
        } else { path };
        if comparable(parent.clone()).starts_with(comparable(data.canonicalize()?)) {
            return Err(Problem::new("second_inside"));
        }
        // A newly mounted drive at the same letter won't have this private
        // directory. Never create it again during an automatic copy.
        let folder = parent.join(format!("Prometheus-{}", new_id()));
        fs::create_dir(&folder)?;
        Ok(Self { folder, last: None, daily: None, failed: false })
    }

    fn file(&self, name: &str) -> Result<PathBuf> {
        if !self.folder.symlink_metadata()?.is_dir() || self.folder.canonicalize()? != self.folder
            || !name.starts_with("prometheus-") || !name.ends_with(".db") || name.contains(['/', '\\', ':']) {
            return Err(unavailable());
        }
        let path = self.folder.join(name);
        for suffix in ["-wal", "-shm", "-journal"] {
            if super::side(&path, suffix).try_exists()? { return Err(unavailable()); }
        }
        Ok(path)
    }

    /// Return false for the same unchanged daily snapshot on the hourly check.
    fn save(&mut self, data: &Path, local: &Path, write: impl FnOnce(&Path, &mut File) -> Result<[u8; 32]>) -> Result<bool> {
        let name = local.file_name().and_then(|n| n.to_str()).ok_or_else(unavailable)?;
        let to = self.file(name)?;
        let work = tempfile::tempdir_in(data)?;
        let daily = !inspect::manual(local);
        let hash = match to.symlink_metadata() {
            Ok(_) => {
                let stamp = fingerprint(local, &to, name)?;
                if daily && self.daily.as_ref() == Some(&stamp) { return Ok(false); }
                // A crash between publishing the file and saving status can
                // leave a complete copy. Accept only the exact same bytes.
                let hash = transfer(local, std::io::sink())?;
                verify(&to, hash, work.path())?;
                hash
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let mut part = NamedTempFile::new_in(&self.folder)?;
                let hash = write(local, part.as_file_mut())?;
                part.as_file().sync_all()?;
                verify(part.path(), hash, work.path())?;
                self.file(name)?;
                part.persist_noclobber(&to).map_err(|e| e.error)?;
                hash
            }
            Err(e) => return Err(e.into()),
        };
        if daily { self.daily = Some(fingerprint(local, &to, name)?); }
        self.last = Some(Verified { name: name.into(), time: now(), hash });
        Ok(true)
    }
}

pub(crate) struct External {
    data: PathBuf,
    gate: tokio::sync::Mutex<()>,
    pending: AtomicUsize,
    // Preserve a warning even if the status file itself could not be updated.
    write_failed: AtomicBool,
}

impl External {
    pub fn new(data: &Path) -> Self {
        Self { data: data.into(), gate: Default::default(), pending: AtomicUsize::new(0), write_failed: AtomicBool::new(false) }
    }

    fn config(&self) -> PathBuf { self.data.join("second-copy.json") }

    fn read(&self) -> Result<Option<Destination>> {
        match fs::read(self.config()) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn store(&self, destination: Option<&Destination>) -> Result<()> {
        let mut part = NamedTempFile::new_in(&self.data)?;
        serde_json::to_writer(&mut part, &destination)?;
        part.as_file().sync_all()?;
        part.persist(self.config()).map_err(|e| e.error)?;
        Ok(())
    }

    fn status(&self) -> Result<Value> {
        let busy = self.pending.load(Ordering::Acquire) > 0;
        let Some(d) = self.read()? else { return Ok(Value::Null) };
        let folder = d.folder.to_string_lossy();
        let display = folder.strip_prefix(r"\\?\").unwrap_or(&folder);
        let display = display.strip_prefix(r"UNC\").map(|p| format!(r"\\{p}")).unwrap_or_else(|| display.into());
        Ok(json!({
            "folder": display, "busy": busy, "failed": d.failed || self.write_failed.load(Ordering::Acquire),
            "last": d.last.map(|v| json!({"name":v.name, "time":v.time}))
        }))
    }

    fn send(&self, path: &Path) -> Result<()> {
        let Some(mut d) = self.read()? else { return Ok(()) };
        let result = d.save(&self.data, path, |p, out| transfer(p, out));
        if matches!(result, Ok(false)) && !d.failed { return Ok(()); }
        d.failed = result.is_err();
        self.store(Some(&d))?;
        result.map(|_| ())
    }

    // Never hold the live database, the daily rotation or a desktop command
    // open while a removable drive is slow. Serialize only external work.
    pub fn queue(self: &Arc<Self>, path: PathBuf) {
        if !self.config().is_file() { return; }
        self.pending.fetch_add(1, Ordering::AcqRel);
        let this = self.clone();
        tokio::spawn(async move {
            let _guard = this.gate.lock().await;
            let worker = this.clone();
            let sent = tokio::task::spawn_blocking(move || worker.send(&path)).await;
            this.write_failed.store(!matches!(sent, Ok(Ok(()))), Ordering::Release);
            this.pending.fetch_sub(1, Ordering::Release);
        });
    }
}

impl App {
    pub fn second_status(&self) -> Result<Value> { self.external.status() }

    pub async fn second_folder(&self, folder: Option<PathBuf>) -> Result<Value> {
        let _guard = self.external.gate.try_lock().map_err(|_| unavailable())?;
        if self.external.pending.load(Ordering::Acquire) > 0 { return Err(unavailable()); }
        let worker = self.external.clone();
        let enabled = folder.is_some();
        tokio::task::spawn_blocking(move || {
            let d = folder.map(|p| Destination::choose(&worker.data, &p)).transpose()?;
            worker.store(d.as_ref())?;
            worker.write_failed.store(false, Ordering::Release);
            Ok::<_, Problem>(())
        }).await.map_err(|_| unavailable())??;
        if enabled {
            let day = today();
            if self.checked.day(&self.copies_dir).as_deref() == Some(&day) {
                self.external.queue(self.copies_dir.join(format!("prometheus-{day}.db")));
            }
        }
        self.second_status()
    }

    pub async fn test_second(&self) -> Result<Value> {
        let _guard = self.external.gate.try_lock().map_err(|_| unavailable())?;
        let (worker, live) = (self.external.clone(), self.store.clone());
        tokio::task::spawn_blocking(move || {
            let d = worker.read()?.ok_or_else(unavailable)?;
            let last = d.last.as_ref().ok_or_else(unavailable)?;
            let path = d.file(&last.name)?;
            let work = tempfile::tempdir_in(&worker.data)?;
            let (restored, before) = verify(&path, last.hash, work.path())?;
            let mut result = inspect::summary(&restored, &live, &worker.data, before)?;
            result["copy"] = inspect::entry(&path);
            Ok(result)
        }).await.map_err(|_| unavailable())?
    }
}

#[cfg(test)]
#[path = "external_checks.rs"]
mod checks;
