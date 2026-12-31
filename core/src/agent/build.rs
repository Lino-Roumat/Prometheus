//! The folder Prometheus makes for what a chat builds, see `core/src/build`. The files in it are what counts. After
//! each change they are kept as versions of what was made in the chat, for the panel, the crafts and the phone.

use super::place::{is_secret, plain, slashes, Folder, Place};
use super::text::Text;
use super::{pieces, look::walk, session::Session, Agent};
use crate::events::Event;
use crate::problem::{Problem, Result};
use crate::store::{built_id, built_path, Act, Built, Chat, Copy, Store};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Another file of a build is not kept as a version, only in the folder. In bytes.
const BIGGEST: u64 = 1 << 20;
/// The files of one build that are kept.
const MOST: usize = 200;

fn refused(why: String) -> Problem {
    Problem::new("files").detail(why)
}

/// Whose folder a session works in, when it is not the one of a project.
pub struct Own {
    /// The chat the folder was made for.
    pub owner: String,
    pub local: bool,
}

/// What a file is for the screen, and the language it is shown in. None for one that is no text to look at.
fn what(path: &str) -> Option<(&'static str, &'static str)> {
    let ending = Path::new(path).extension()?.to_string_lossy().to_lowercase();
    Some(match ending.as_str() {
        "html" | "htm" => ("web", "html"),
        "js" | "mjs" => ("code", "javascript"),
        "css" => ("code", "css"),
        "json" => ("code", "json"),
        "ts" => ("code", "typescript"),
        "py" => ("code", "python"),
        "md" => ("document", "markdown"),
        "txt" => ("document", "text"),
        "svg" => ("web", "svg"),
        _ => return None,
    })
}

/// The files in the folder that are kept, by their paths, with "\n" at the line ends.
fn files(root: &Path) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for (path, dir) in walk(root, Some(8)) {
        let name = slashes(path.strip_prefix(root).unwrap_or(&path));
        if dir || path.is_symlink() || what(&name).is_none() || is_secret(&name) || name.rsplit('/').next() == Some("game-kit.js") || !pieces::is(&name).is_empty() || path.metadata().is_ok_and(|m| m.len() > BIGGEST) {
            continue;
        }
        if let Some(words) = fs::read(&path).ok().and_then(|b| String::from_utf8(b).ok()) {
            out.insert(name, words.replace("\r\n", "\n"));
        }
        if out.len() == MOST {
            break;
        }
    }
    out
}

/// Keeps what the folder says now with an answer, where it is not what was kept last. True when something was new.
/// `back` for files that are there again after somebody put them away.
fn keep(store: &Store, root: &Path, owner: &str, message: &str, local: bool, back: bool) -> Result<bool> {
    let known = store.built(owner)?;
    // what a thread makes belongs to the chat it works for
    let own = store.message(message)?.chat_id == owner;
    let home = if own { Some(message.to_string()) } else { store.last_answer(owner)? };
    let now = files(root);
    let mut new = false;
    for Built { path, last, deleted } in &known {
        if !*deleted && !now.contains_key(path) && !root.join(path).exists() {
            store.put_away(&last.creation, true)?;
            new = true;
        }
    }
    let mut now: Vec<_> = now.into_iter().collect();
    now.sort();
    for (path, words) in now {
        let before = known.iter().find(|b| b.path == path);
        let same = before.is_some_and(|b| b.last.content == words);
        if before.is_some_and(|b| b.deleted) && (back || !same) {
            store.put_away(&before.unwrap().last.creation, false)?;
            new = true;
        }
        if same {
            continue;
        }
        let Some(id) = before.map(|b| b.last.creation.clone()).or_else(|| home.as_deref().map(|h| built_id(h, &path))) else { continue };
        let (kind, language) = what(&path).unwrap_or(("code", ""));
        store.bring(message, &Copy { id, name: path, kind: kind.into(), language: language.into(), content: words }, Act::Changed, local)?;
        new = true;
    }
    Ok(new)
}

impl Session {
    /// The files of a build are versions too. Nothing for the folder of a project.
    pub(super) fn keep_build(&self, message: &str) {
        let Some(b) = &self.build else { return };
        let kept = keep(&self.store, &self.folder.root, &b.owner, message, b.local, false);
        self.said(message, &b.owner, kept);
    }

    fn said(&self, message: &str, owner: &str, kept: Result<bool>) {
        tell_versions(&self.store, &self.tell, message, owner, kept);
    }
}

fn tell_versions(store: &Store, tell: &crate::events::Tell, message: &str, owner: &str, kept: Result<bool>) {
    match kept {
        Ok(false) => {}
        Ok(true) => {
            let mut chats = vec![owner.to_string()];
            chats.extend(store.message(message).ok().map(|m| m.chat_id).filter(|c| c != owner));
            tell(Event::Versions { chats });
        }
        Err(problem) => tell(Event::Problem { problem }),
    }
}

impl Agent {
    /// Makes the folder of a chat, with what was built in it before: a branch goes on with its own.
    pub fn begin_build(&self, chat: &str, name: &str) -> Result<PathBuf> {
        let refused = |e: std::io::Error| Problem::new("files").detail(e.to_string());
        fs::create_dir_all(&self.builds).map_err(refused)?;
        let root = make(&self.builds, name).map_err(refused)?;
        let made = self.undo.check(&root).and_then(|root| {
            self.seed(chat, &root)?;
            self.store.set_chat_folder(chat, Some(&plain(&root)))?;
            Ok(root)
        });
        if made.is_err() {
            let _ = fs::remove_dir(&root);
        }
        let root = made?;
        (self.tell)(Event::Chat { chat: self.store.chat(chat)? });
        Ok(root)
    }

    /// Writes the files of the build as they were kept last.
    fn seed(&self, chat: &str, root: &Path) -> Result<()> {
        let folder = Folder { root: root.to_path_buf(), never: self.never.clone() };
        for Built { path, last, .. } in self.store.built(chat)?.into_iter().filter(|b| !b.deleted) {
            // the paths can come from an import
            let Some(place) = folder.find(&path).ok().filter(|p| p.inside && p.name == path && what(&path).is_some()) else { continue };
            place.path.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::write(&place.path, &last.content)).map_err(|e| Problem::new("files").detail(e.to_string()))?;
            let _ = pieces::beside(&folder, &self.screen, &place, &last.content);
        }
        Ok(())
    }

    /// A file that was changed in another chat, as something made there, goes into the folder. What the folder says
    /// counts when it was changed too.
    pub fn catch_up(&self, chat: &str) -> Result<()> {
        let Some(folder) = self.store.chat(chat)?.folder else { return Ok(()) };
        let all = self.store.versions(chat)?;
        let place = Folder { root: PathBuf::from(&folder).canonicalize().map_err(|_| Problem::new("folder_missing").detail(&folder))?, never: self.never.clone() };
        for Built { path, last, deleted } in self.store.built(chat)? {
            let Some(at) = place.find(&path).ok().filter(|p| !deleted && last.message.is_none() && p.inside && p.name == path) else { continue };
            let Ok(now) = Text::read(&at.path, &path) else { continue };
            let older = all.iter().any(|v| v.creation == last.creation && v.file != last.file && v.content == now.words);
            if now.words != last.content && older {
                now.with(last.content.clone()).write(&at.path, &path).map_err(|e| Problem::new("files").detail(e))?;
            }
        }
        Ok(())
    }

    /// Nothing came of it, so the folder goes again. One with anything in it always stays.
    pub fn drop_empty(&self, chat: &Chat) -> Result<()> {
        let Some(folder) = &chat.folder else { return Ok(()) };
        if self.store.gave_work(&chat.id)? || fs::remove_dir(folder).is_err() {
            return Ok(());
        }
        self.store.set_chat_folder(&chat.id, None)?;
        (self.tell)(Event::Chat { chat: self.store.chat(&chat.id)? });
        Ok(())
    }

    /// Something a chat built was changed in another one, or that was taken back. The folder follows when it still says
    /// `before`. Without a folder there is nothing to do: a new one gets the newest version.
    pub fn pass_on(&self, creation: &str, before: &str, words: &str) -> Result<()> {
        let (Some(path), Some(owner)) = (built_path(creation), self.store.home_of(creation)?) else { return Ok(()) };
        let Some(folder) = self.store.chat(&owner)?.folder.and_then(|f| PathBuf::from(f).canonicalize().ok()) else { return Ok(()) };
        let place = Folder { root: folder, never: self.never.clone() }.find(path).map_err(refused)?;
        // the paths can come from an import
        if !place.inside {
            return Err(Problem::new("bad_request"));
        }
        if let Ok(now) = Text::read(&place.path, path).map(|t| (t.words == before).then_some(t)) {
            now.ok_or_else(|| Problem::new("file_changed"))?.with(words.to_string()).write(&place.path, path).map_err(refused)?;
        }
        Ok(())
    }

    /// Where a file of a build lies, and what it says.
    fn read_build(&self, owner: &str, path: &str) -> Result<(Folder, Place, Text)> {
        let folder = self.store.works_in(owner)?.ok_or_else(|| Problem::new("folder_missing"))?.folder;
        let root = PathBuf::from(&folder).canonicalize().map_err(|_| Problem::new("folder_missing").detail(&folder))?;
        let folder = Folder { root, never: self.never.clone() };
        let place = folder.find(path).map_err(refused)?;
        if !place.inside {
            return Err(Problem::new("bad_request"));
        }
        let says = Text::read(&place.path, &place.name).map_err(refused)?;
        Ok((folder, place, says))
    }

    pub fn build_says(&self, owner: &str, path: &str) -> Result<String> {
        Ok(self.read_build(owner, path)?.2.words)
    }

    /// The person changed a file of a build by hand. It is a change of `answer`, which can be undone like any other.
    pub fn write_build(&self, answer: &str, owner: &str, path: &str, words: &str, local: bool) -> Result<()> {
        let (folder, place, old) = self.read_build(owner, path)?;
        let task = self.undo.begin(&folder.root)?.task;
        if let Err(p) = self.store.begin_changes(answer, &task, &plain(&folder.root)) {
            let _ = self.undo.forget(&task);
            return Err(p);
        }
        let written = old.with(words.to_string()).write(&place.path, &place.name).map_err(refused);
        // the sprites or the touch buttons it uses now
        let _ = pieces::beside(&folder, &self.screen, &place, words);
        super::session::finish(&self.undo, &self.store, answer, &task)?;
        written?;
        self.keep_folder(answer, owner, &folder.root, local, false);
        Ok(())
    }

    fn keep_folder(&self, answer: &str, owner: &str, root: &Path, local: bool, back: bool) {
        let kept = keep(&self.store, root, owner, answer, local, back);
        tell_versions(&self.store, &self.tell, answer, owner, kept);
    }

    /// The folder went back, or came again. Its versions follow.
    pub(super) fn follow(&self, message: &str, back: bool) -> Result<()> {
        let m = self.store.message(message)?;
        let Some(works) = self.store.works_in(&m.chat_id)? else { return Ok(()) };
        let Some(owner) = works.chat else { return Ok(()) };
        let mut kept = Ok(false);
        if !back {
            for file in self.store.built_by(message)? {
                match self.store.take_back_version(&file) {
                    Ok(gone) => kept = kept.map(|k| k || gone),
                    Err(p) => kept = Err(p),
                }
            }
        }
        let after = keep(&self.store, Path::new(&works.folder), &owner, message, m.place == Some(crate::models::Place::Local), true);
        tell_versions(&self.store, &self.tell, message, &owner, kept.and_then(|k| after.map(|a| a || k)));
        Ok(())
    }
}

/// A new folder with this name, or with a number behind it when there is one already.
fn make(base: &Path, name: &str) -> std::io::Result<PathBuf> {
    for n in 1.. {
        let at = base.join(if n == 1 { name.to_string() } else { format!("{name} {n}") });
        match fs::create_dir(&at) {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && n < 1000 => {}
            done => return done.map(|()| at),
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_one_of_the_same_name_gets_a_number() {
        let dir = tempfile::tempdir().unwrap();
        let name = |p: PathBuf| p.file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!([0; 3].map(|_| name(make(dir.path(), "Card game").unwrap())), ["Card game", "Card game 2", "Card game 3"]);
    }

    #[test]
    fn only_what_can_be_looked_at_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        for (path, words) in [("index.html", "<p>\r\n"), ("js/game.js", "1"), ("game-kit.js", "x"), ("node_modules/a.js", "x"), ("a.png", "x"), (".env", "x"), ("notes.md", "n")] {
            let at = dir.path().join(path);
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, words).unwrap();
        }
        fs::write(dir.path().join("old.js"), b"\xff\xfe").unwrap();
        let mut all: Vec<_> = files(dir.path()).into_iter().collect();
        all.sort();
        assert_eq!(all, [("index.html", "<p>\n"), ("js/game.js", "1"), ("notes.md", "n")].map(|(a, b)| (a.to_string(), b.to_string())));
    }
}
