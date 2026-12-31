//! Going back to a copy the person chose. The running app only gets the copy ready. The next start puts it in place,
//! before anything has the data open, and moves what was there into the copies. So there is always a way back.
use super::{copies, inspect, install, prepare, side, today};
use crate::problem::{Problem, Result};
use crate::store::{now, Store};
use crate::App;
use rusqlite::Connection;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How long a start waits for the app that just closed to let go of its data.
const PATIENCE: Duration = Duration::from_secs(10);

fn waiting(data: &Path) -> PathBuf {
    data.join("going-back")
}

/// Makes a checked and upgraded version of the chosen copy, for the next start. Nothing else changes yet.
fn get_ready(data: &Path, dir: &Path, selected: &str) -> Result<()> {
    let copy = copies(dir).into_iter().find(|p| p.file_name().is_some_and(|n| n == selected)).ok_or_else(|| Problem::new("copy_unavailable"))?;
    let work = tempfile::tempdir_in(data)?;
    let staged = work.path().join("staged.db");
    prepare(&copy, &staged)?;
    let store = Store::open(&staged)?;
    store.rebuild_search()?;
    store.came_from_a_copy()?;
    drop(store);
    if side(&staged, "-wal").try_exists()? {
        return Err(Problem::new("storage"));
    }
    Store::verify(&staged)?;
    let waiting = waiting(data);
    if waiting.try_exists()? {
        fs::remove_dir_all(&waiting)?;
    }
    fs::create_dir(&waiting)?;
    // its name says which copy it is, and it only gets it when it is complete
    fs::rename(&staged, waiting.join(selected))?;
    Ok(())
}

/// At a start, before the data is opened: puts the copy in place that the person chose before. Says how it went, or
/// nothing when none was chosen. When it fails, the data stays the way it was.
pub(crate) fn finish(data: &Path, dir: &Path) -> Option<Problem> {
    finish_within(data, dir, PATIENCE)
}

fn finish_within(data: &Path, dir: &Path, patience: Duration) -> Option<Problem> {
    let waiting = waiting(data);
    let chosen = copies(&waiting).pop()?;
    let name = chosen.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let done = swap(&data.join("prometheus.db"), dir, &chosen, patience);
    let _ = fs::remove_dir_all(&waiting);
    Some(Problem::new(if done.is_ok() { "went_back" } else { "go_back_failed" }).detail(name))
}

fn swap(file: &Path, dir: &Path, chosen: &Path, patience: Duration) -> Result<()> {
    if !file.try_exists()? {
        // the last start was cut off after it had moved the data into the copies
        return install(file, chosen).map(drop);
    }
    drop(Store::open(file)?);
    Store::verify(file)?;
    // comes last, because each look at the data can leave empty files beside it
    let until = Instant::now() + patience;
    while !alone(file)? {
        pause(until)?;
    }
    fs::create_dir_all(dir)?;
    let kept = dir.join(format!("prometheus-{}T{}-back.db", today(), now()));
    // Windows moves no file that somebody still reads, such as the app that just closed or a virus scanner
    while let Err(e) = fs::rename(file, &kept) {
        pause(until).map_err(|_| e)?;
    }
    if let Err(e) = install(file, chosen) {
        fs::rename(&kept, file)?;
        return Err(e);
    }
    Ok(())
}

/// Whether everything is in the one file. While another app has it open, part of it may be beside it.
fn alone(file: &Path) -> Result<bool> {
    let db = Connection::open(file)?;
    db.busy_timeout(Duration::from_secs(1))?;
    db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
    drop(db);
    for suffix in ["-wal", "-shm", "-journal"] {
        if side(file, suffix).try_exists()? { return Ok(false); }
    }
    Ok(true)
}

fn pause(until: Instant) -> Result<()> {
    if Instant::now() >= until { return Err(Problem::new("storage")); }
    std::thread::sleep(Duration::from_millis(100));
    Ok(())
}

/// What the person left when they went back. They can return to it, so what lies beside the saved data for it stays.
pub(crate) fn left(dir: &Path) -> Result<Vec<Store>> {
    copies(dir).iter().filter(|p| inspect::left(p)).map(|p| Store::look(p)).collect()
}

impl App {
    /// Desktop shell only. The app has to close right after, and goes back when it opens again.
    pub async fn use_copy(&self, selected: String) -> Result<()> {
        self.idle()?;
        let dir = self.copies_dir.clone();
        let data = dir.parent().ok_or_else(|| Problem::new("copy_unavailable"))?.to_path_buf();
        tokio::task::spawn_blocking(move || get_ready(&data, &dir, &selected)).await.map_err(|_| Problem::new("copy_unavailable"))?
    }

    /// The projects there are, and those the person can return to.
    pub fn known_projects(&self) -> Result<Vec<String>> {
        let mut all = self.store.project_ids()?;
        for store in left(&self.copies_dir)? {
            all.extend(store.project_ids()?);
        }
        // the apps a chat built have a place of their own for what they keep
        for store in left(&self.copies_dir)?.iter().chain([self.store.as_ref()]) {
            // one from before there were any has none
            all.extend(store.building_chats().unwrap_or_default().iter().map(|c| crate::agent::apps::of_chat(c)));
        }
        Ok(all)
    }
}

#[cfg(test)]
#[path = "back_checks.rs"]
mod checks;
