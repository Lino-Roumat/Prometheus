//! The programs a skill brings. They run like those the coding agent writes: in the project's folder, inside the
//! fence, without internet unless the person allows it. And the person is asked each time, because somebody else
//! wrote them. While an answer works, they lie in the project under `.skills`, and only unchanged copies are removed afterwards.

use super::tongue::PLACE;
use crate::problem::{Problem, Result};
use crate::store::{Skill, Store};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::LazyLock;

/// The skills whose programs a command line, or the folder it starts in, names.
pub fn named(line: &str, folder: &str) -> Vec<String> {
    static IN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\.skills[/\\]+([\p{L}\p{N}-]+)").unwrap());
    let mut out: Vec<String> = vec![];
    for c in IN.captures_iter(line).chain(IN.captures_iter(folder)) {
        if !out.contains(&c[1].to_string()) {
            out.push(c[1].to_string());
        }
    }
    out
}

/// The line goes to the place of the skills without saying to which one, as in `cd .skills`. Then the person could not
/// be asked about it, so it isn't run.
pub fn hides(line: &str, folder: &str) -> bool {
    static ALL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\.skills\b(?:[/\\]+([\p{L}\p{N}-]+))?").unwrap());
    ALL.captures_iter(line).chain(ALL.captures_iter(folder)).any(|c| c.get(1).is_none() || !c[0].starts_with(PLACE))
}

/// Keep the content fingerprints while the person decides. An update may replace
/// a program without changing its name or the skill's id.
pub struct Approval {
    id: String,
    name: String,
    hashes: Vec<(String, [u8; 32])>,
}

pub fn found(store: &Store, names: &[String]) -> Result<Vec<Approval>> {
    let mut found = vec![];
    for name in names {
        if let Some(s) = store.skill_named(name)?.filter(|s| s.on && !s.files.is_empty()) {
            let bundle = Bundle::read(store, &s)?;
            found.push(Approval { id: s.id, name: s.name, hashes: bundle.hashes() });
        }
    }
    Ok(found)
}

const MARK: &[u8] = b"# Temporary skill files for Prometheus\n*\n";

fn conflict() -> Problem {
    Problem::new("files").detail("The contents of .skills changed")
}

fn plain(path: &Path) -> Option<fs::Metadata> {
    let m = path.symlink_metadata().ok()?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Includes directory junctions.
        if m.file_attributes() & 0x400 != 0 { return None; }
    }
    (!m.is_symlink()).then_some(m)
}

fn folder(path: &Path) -> bool {
    plain(path).is_some_and(|m| m.is_dir())
}

fn same(file: &Path, hash: &[u8; 32]) -> bool {
    if !plain(file).is_some_and(|m| m.is_file() && m.len() <= 16 << 20) { return false; }
    let Ok(mut input) = fs::File::open(file) else { return false };
    let mut digest = Sha256::new();
    let mut chunk = [0; 8192];
    loop {
        match input.read(&mut chunk) {
            Ok(0) => return digest.finalize().as_slice() == hash,
            Ok(n) => digest.update(&chunk[..n]),
            Err(_) => return false,
        }
    }
}

/// Used for the prompt only. A matching .gitignore never authorizes removal or replacement.
pub fn taken(root: &Path) -> bool {
    let all = root.join(PLACE);
    all.symlink_metadata().is_ok() && !(folder(&all) && same(&all.join(".gitignore"), &Sha256::digest(MARK).into()))
}

pub struct Bundle {
    pub name: String,
    pub files: Vec<(String, Vec<u8>)>,
}

impl Bundle {
    fn read(store: &Store, skill: &Skill) -> Result<Self> {
        let mut files = store.skill_files(&skill.id)?;
        if files.is_empty() { return Err(conflict()); }
        let text = super::read::write(&skill.name, &skill.about, &skill.words, false);
        files.push(("SKILL.md".into(), text.into_bytes()));
        Ok(Self { name: skill.name.clone(), files })
    }

    fn hashes(&self) -> Vec<(String, [u8; 32])> {
        self.files.iter().map(|(name, bytes)| (name.clone(), Sha256::digest(bytes).into())).collect()
    }
}

pub fn bundles(store: &Store, skills: &[Approval]) -> Result<Vec<Bundle>> {
    skills.iter().map(|s| {
        let current = store.skill_named(&s.name)?.filter(|k| k.on && k.id == s.id).ok_or_else(conflict)?;
        let bundle = Bundle::read(store, &current)?;
        if bundle.hashes() != s.hashes { return Err(conflict()); }
        Ok(bundle)
    }).collect()
}

/// Only paths successfully created by this task are eligible for cleanup.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Staged {
    files: BTreeMap<String, [u8; 32]>,
    dirs: BTreeSet<String>,
}

fn valid(name: &str) -> bool {
    !name.contains('\\') && super::bundle::safe(name)
}

impl Staged {
    pub fn empty(&self) -> bool {
        self.dirs.is_empty()
    }

    fn put(&mut self, root: &Path, name: &str, data: &[u8]) -> Result<()> {
        if !valid(name) { return Err(conflict()); }
        let all = root.join(PLACE);
        // All parent prefixes, starting with .skills itself.
        for end in std::iter::once(0).chain(name.match_indices('/').map(|(i, _)| i)) {
            let dir = &name[..end];
            let path = if dir.is_empty() { all.clone() } else { all.join(dir) };
            if !self.dirs.contains(dir) {
                fs::create_dir(&path)?;
                self.dirs.insert(dir.into());
            }
            if !folder(&path) { return Err(conflict()); }
        }
        let file = all.join(name);
        let hash: [u8; 32] = Sha256::digest(data).into();
        if let Some(old) = self.files.get(name) {
            // Repeated commands may reuse the original copy, never overwrite edits.
            return if *old == hash && same(&file, old) { Ok(()) } else { Err(conflict()) };
        }
        fs::File::create_new(&file)?.write_all(data)?;
        self.files.insert(name.into(), hash);
        Ok(())
    }

    pub fn place(&mut self, root: &Path, bundles: &[Bundle]) -> Result<()> {
        if !folder(root) || fs::canonicalize(root)? != root { return Err(conflict()); }
        self.put(root, ".gitignore", MARK)?;
        for bundle in bundles {
            if !valid(&bundle.name) || bundle.name.contains('/') { return Err(conflict()); }
            let mut expected = BTreeSet::new();
            for (file, data) in &bundle.files {
                let name = format!("{}/{file}", bundle.name);
                self.put(root, &name, data)?;
                expected.insert(name);
            }
            // Never run an extra script left by a previous command, or erase it to make room.
            let mut dirs = vec![bundle.name.clone()];
            while let Some(dir) = dirs.pop() {
                let path = root.join(PLACE).join(&dir);
                if !folder(&path) { return Err(conflict()); }
                for entry in fs::read_dir(path)? {
                    let child = entry?.file_name().into_string().map_err(|_| conflict())?;
                    let name = format!("{dir}/{child}");
                    if self.dirs.contains(&name) {
                        dirs.push(name);
                    } else if !expected.contains(&name) {
                        return Err(conflict());
                    }
                }
            }
        }
        Ok(())
    }

    pub fn clear(&mut self, root: &Path) {
        let staged = std::mem::take(self);
        let all = root.join(PLACE);
        if staged.empty() || !folder(root) || fs::canonicalize(root).as_deref().ok() != Some(root) || !folder(&all) { return; }
        // Check every ancestor again, including after a restart. Never follow a replaced directory.
        let safe = |name: &str| valid(name) && Path::new(name).ancestors().skip(1).all(|p| folder(&all.join(p)));
        for (name, hash) in &staged.files {
            let path = all.join(name);
            if safe(name) && same(&path, hash) {
                let _ = fs::remove_file(path);
            }
        }
        for dir in staged.dirs.iter().rev() {
            let path = if dir.is_empty() { all.clone() } else { all.join(dir) };
            if (dir.is_empty() || safe(dir)) && folder(&path) {
                let _ = fs::remove_dir(path); // Only succeeds when empty.
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updated_script_with_the_same_name_needs_new_approval() {
        let data = tempfile::tempdir().unwrap();
        let store = Store::open(&data.path().join("test.db")).unwrap();
        let mut sample = crate::skills::ready::all()[0].to_save();
        sample.files = vec![("run.py".into(), b"first".to_vec())];
        let saved = store.add_skills(&[sample.clone()]).unwrap().remove(0);
        let approved = found(&store, &[saved.name]).unwrap();
        assert_eq!(bundles(&store, &approved).unwrap().len(), 1);
        sample.files[0].1 = b"other".to_vec();
        store.rewrite_skill(&saved.id, &sample).unwrap();
        assert!(bundles(&store, &approved).is_err());
    }

    #[test]
    fn a_repeated_command_cannot_pick_up_an_extra_program() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().canonicalize().unwrap();
        let mut staged = Staged::default();
        let bundles = [Bundle { name: "pdf".into(), files: vec![("scripts/read.py".into(), vec![])] }];
        staged.place(&root, &bundles).unwrap();
        let extra = root.join(".skills/pdf/scripts/extra.py");
        fs::write(&extra, "new").unwrap();
        assert!(staged.place(&root, &bundles).is_err());
        staged.clear(&root);
        assert_eq!(fs::read_to_string(extra).unwrap(), "new");
    }

    #[test]
    fn a_folder_of_the_person_is_never_touched() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path().canonicalize().unwrap();
        let own = root.join(PLACE);
        fs::create_dir(&own).unwrap();
        fs::write(own.join("mine.md"), "mine").unwrap();
        assert!(taken(&root));
        let mut staged = Staged::default();
        assert!(staged.place(&root, &[]).is_err());
        staged.clear(&root);
        assert_eq!(fs::read_to_string(own.join("mine.md")).unwrap(), "mine");
    }

    #[test]
    fn a_command_names_its_skill() {
        assert_eq!(named(r"python .skills/pdf/scripts/a.py x.pdf; python .\.skills\docx\b.py", "."), ["pdf", "docx"]);
        assert_eq!(named("python a.py", ".skills/pdf/scripts"), ["pdf"]);
        assert!(named("python skills/a.py", ".").is_empty());
        for line in ["cd .skills; python pdf/a.py", "python .skills/*/a.py", "python .skills/pdf/a.py; ls .skills", "python .SKILLS/pdf/a.py", "$d = '.skills'"] {
            assert!(hides(line, "."), "{line}");
        }
        assert!(hides("python pdf/a.py", ".skills") && !hides("python .skills/pdf/a.py; python .skills\\docx\\b.py", ".skills/pdf") && !hides("ls my.skillset", "."));
    }
}
