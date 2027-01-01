//! Keeps a build as it is now, and puts it back when what came after was worse. See core/src/plan.

use super::look::walk;
use super::pages::matters;
use super::place::{is_secret, slashes, Folder};
use super::session::{Session, State};
use super::text::Text;
use crate::plan::open;
use crate::tools::{At, Reply, StepState};
use regex::Regex;
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::sync::{Arc, LazyLock};

use super::undo::restore::{conflict, inside};
use sha2::{Digest, Sha256};
use std::io::{self, Write as _};
use std::path::Path;

type Hash = [u8; 32];

/// Keep the exact bytes (including BOM and line endings) and a cursor into this answer's writes.
#[derive(Clone)]
pub struct Files {
    saved: BTreeMap<String, String>,
    cursor: usize,
}

pub(super) struct Write {
    name: String,
    before: Option<Hash>,
    after: Option<Hash>,
}

fn hash(words: &str) -> Hash {
    Sha256::digest(words.as_bytes()).into()
}

impl Write {
    pub(super) fn new(name: &str, before: Option<&Text>, after: Option<&Text>) -> Self {
        let digest = |t: &Text| hash(&t.encoded());
        Self { name: name.into(), before: before.map(digest), after: after.map(digest) }
    }
}

const MOST: usize = 300;
const BIGGEST: usize = 6 << 20;

fn read(path: &Path) -> io::Result<Option<String>> {
    match path.symlink_metadata() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Ok(m) if m.is_file() && m.len() <= BIGGEST as u64 => fs::read_to_string(path).map(Some),
        _ => Err(io::Error::other("not a small ordinary file")),
    }
}

fn snapshot(folder: &Folder) -> Option<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    let mut size = 0;
    for (path, _) in walk(&folder.root, Some(6)).filter(|(_, dir)| !dir) {
        let name = slashes(path.strip_prefix(&folder.root).ok()?);
        if !matters(&name) || is_secret(&name) {
            continue;
        }
        let words = read(&path).ok()??;
        size += words.len();
        if out.len() == MOST || size > BIGGEST || words.contains('\0') {
            return None;
        }
        out.insert(name, words);
    }
    Some(out)
}

impl Session {
    pub fn keep(&self) -> Option<Files> {
        let state = self.state();
        Some(Files { saved: snapshot(&self.folder)?, cursor: state.repairs.len() })
    }

    pub async fn put_back(self: &Arc<Self>, files: Files, chat: &str, message: &str) -> bool {
        let at = At { round: 0, chat_id: chat, message_id: message, room: 0, show: &|_| {}, ask: &|_| Box::pin(async { Reply::default() }) };
        let done = self.change(&json!({}), &at, move |s, state| {
            let task = state.task.as_deref().ok_or("Missing undo task")?;
            let copy = s.undo.repair(task, &files.saved).map_err(|p| p.code)?;
            let complete = files.restore(&s.folder, state);
            if complete {
                state.repairs.truncate(files.cursor);
                let _ = fs::remove_file(copy);
            }
            // Even a partial restore must update the versions shown in the panel.
            Ok((String::new(), json!({ "complete": complete })))
        }).await;
        done.state == StepState::Done && done.shown["complete"] == true
    }

    /// A page of the folder with the scripts and styles it uses, for whoever reads all of it at once.
    pub fn whole(&self, page: &str) -> Option<(String, String)> {
        static BESIDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)(?:<script\b[^>]*?\bsrc|<link\b[^>]*?\bhref)\s*=\s*["']?([^"'\s>?#]+)"#).unwrap());
        let place = self.folder.find(page).ok().filter(|p| p.inside)?;
        let html = Text::read(&place.path, page).ok()?.words;
        let folder = page.rsplit_once('/').map_or(String::new(), |(f, _)| format!("{f}/"));
        let mut all = open::page_read(&html);
        for c in BESIDE.captures_iter(&html) {
            let name = format!("{folder}{}", c[1].trim_start_matches("./"));
            // the pieces are ours, and their guides say what they do
            let Some(file) = self.folder.find(&name).ok().filter(|p| p.inside && matters(&p.name) && !super::pieces::supplied(&p.name)) else { continue };
            if let Ok(text) = Text::read(&file.path, &name) {
                all.push_str(&format!("\n\n/* {} */\n{}", file.name, open::read(&text.words)));
            }
        }
        Some((html, all))
    }
}

impl Files {
    fn restore(&self, folder: &Folder, state: &mut State) -> bool {
        // A manual change between two tool calls breaks the chain, even if a later
        // targeted edit incorporated it into the AI's latest output.
        let mut paths = BTreeMap::new();
        for write in &state.repairs[self.cursor..] {
            let name = &write.name;
            if is_secret(name) {
                continue;
            }
            let expected = paths.entry(name.clone()).or_insert_with(|| Some(self.saved.get(name).map(|w| hash(w))));
            if *expected == Some(write.before) {
                *expected = Some(write.after);
            } else {
                *expected = None;
            }
        }
        let mut complete = true;
        for (name, chain) in paths {
            state.seen.remove(&name);
            state.made.remove(&name);
            let target = self.saved.get(&name).map(String::as_str);
            let Some(expected) = chain else {
                complete = false;
                continue;
            };
            if restore_one(folder, &name, expected, target).is_err() {
                complete = false;
            }
        }
        snapshot(folder).as_ref() == Some(&self.saved) && complete
    }
}

fn restore_one(folder: &Folder, name: &str, expected: Option<Hash>, target: Option<&str>) -> io::Result<()> {
    let place = folder.find(name).map_err(io::Error::other)?;
    if !place.inside || place.name != name || place.path != folder.root.join(name) {
        return Err(io::Error::other("path changed"));
    }
    inside(&folder.root, name)?;
    let path = &place.path;
    let now = read(path)?;
    if conflict(now.as_deref().map(hash), expected, target.map(hash), |a, b| a == b) {
        return Err(io::Error::other("changed outside this repair"));
    }
    if now.as_deref() == target {
        return Ok(());
    }
    let parent = path.parent().unwrap();
    let stage = target.map(|words| -> io::Result<_> {
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        file.write_all(words.as_bytes())?;
        if now.is_some() {
            file.as_file().set_permissions(path.metadata()?.permissions())?;
        }
        file.as_file().sync_all()?;
        Ok(file)
    }).transpose()?;
    inside(&folder.root, name)?;
    install(path, now, || {
        if let Some(file) = stage {
            file.persist_noclobber(path).map_err(|e| e.error)?;
        }
        Ok(())
    })
}

fn install(path: &Path, now: Option<String>, publish: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
    // Claim the actual entry, then check it again. A save racing the first read
    // either travels with the entry or wins the vacant path. Never replace a winner.
    let old = path.with_file_name(format!(".prometheus-{}.tmp", crate::store::new_id()));
    if now.is_some() {
        if path.symlink_metadata()?.permissions().readonly() {
            return Err(io::Error::other("protected file"));
        }
        fs::rename(path, &old)?;
    }
    let result = if now.is_some() && read(&old).as_ref().ok() != Some(&now) {
        Err(io::Error::other("changed during restore"))
    } else {
        publish()
    };
    if now.is_some() {
        if result.is_err() {
            // If another save already won, leave the displaced file beside it.
            fs::hard_link(&old, path)?;
        } else if read(&old)? != now {
            // An editor still had the old file open during publication.
            return Err(io::Error::other("displaced file changed"));
        }
        fs::remove_file(old)?;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, Folder, State) {
        let dir = tempfile::tempdir().unwrap();
        let folder = Folder { root: dir.path().canonicalize().unwrap(), never: vec![] };
        (dir, folder, State::default())
    }

    fn change(state: &mut State, name: &str, before: Option<&str>, after: Option<&str>) {
        state.repairs.push(Write { name: name.into(), before: before.map(hash), after: after.map(hash) });
    }

    #[test]
    fn interrupted_repair_keeps_partial_bytes_and_restores_independent_files() {
        let (_dir, folder, mut state) = setup();
        let root = &folder.root;
        let original = "\u{feff}let a = 1;\r\n";
        for name in ["a.js", "b.js", "c.js", "d.js"] {
            fs::write(root.join(name), original).unwrap();
            change(&mut state, name, Some(original), Some("failed"));
        }
        let files = Files { saved: snapshot(&folder).unwrap(), cursor: 0 };
        // One already restored, one interrupted, one still AI-owned, one manually deleted.
        fs::write(root.join("b.js"), "fai").unwrap();
        fs::write(root.join("c.js"), "failed").unwrap();
        fs::remove_file(root.join("d.js")).unwrap();
        assert!(!files.restore(&folder, &mut state));
        for name in ["a.js", "c.js"] {
            assert_eq!(fs::read_to_string(root.join(name)).unwrap(), original);
        }
        assert_eq!(fs::read_to_string(root.join("b.js")).unwrap(), "fai");
        assert!(!root.join("d.js").exists());
    }

    #[test]
    fn external_rename_and_an_edit_between_repairs_break_ownership() {
        let (_dir, folder, mut state) = setup();
        let root = &folder.root;
        for name in ["a.js", "b.js"] {
            fs::write(root.join(name), "good").unwrap();
            change(&mut state, name, Some("good"), Some("bad"));
        }
        let files = Files { saved: snapshot(&folder).unwrap(), cursor: 0 };
        fs::write(root.join("a.js"), "bad").unwrap();
        fs::rename(root.join("a.js"), root.join("moved.js")).unwrap();
        change(&mut state, "b.js", Some("manual"), Some("manual + AI"));
        fs::write(root.join("b.js"), "manual + AI").unwrap();
        assert!(!files.restore(&folder, &mut state));
        assert!(!root.join("a.js").exists());
        assert_eq!(fs::read_to_string(root.join("moved.js")).unwrap(), "bad");
        assert_eq!(fs::read_to_string(root.join("b.js")).unwrap(), "manual + AI");
    }

    #[test]
    fn only_a_confirmed_ai_deletion_can_be_reversed_and_recreation_wins() {
        let (_dir, folder, mut state) = setup();
        let path = folder.root.join("a.js");
        fs::write(&path, "original").unwrap();
        let files = Files { saved: snapshot(&folder).unwrap(), cursor: 0 };
        change(&mut state, "a.js", Some("original"), None);
        fs::remove_file(&path).unwrap();
        assert!(files.restore(&folder, &mut state));
        fs::write(&path, "mine").unwrap();
        assert!(!files.restore(&folder, &mut state));
        assert_eq!(fs::read_to_string(path).unwrap(), "mine");
    }

    #[test]
    fn failed_publication_returns_the_original_unless_an_editor_won_the_path() {
        let (_dir, folder, _) = setup();
        let path = folder.root.join("a.js");
        fs::write(&path, "failed").unwrap();
        for racing in [false, true] {
            let result = install(&path, read(&path).unwrap(), || {
                if racing {
                    fs::write(&path, "manual")?;
                }
                Err(io::Error::other("interrupted publication"))
            });
            assert!(result.is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), if racing { "manual" } else { "failed" });
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_replaced_parent_cannot_redirect_a_restore() {
        let (_dir, folder, _) = setup();
        let outside = tempfile::tempdir().unwrap();
        let path = outside.path().join("a.js");
        fs::write(&path, "bad").unwrap();
        std::os::unix::fs::symlink(outside.path(), folder.root.join("src")).unwrap();
        assert!(restore_one(&folder, "src/a.js", Some(hash("bad")), Some("good")).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "bad");
    }
}
