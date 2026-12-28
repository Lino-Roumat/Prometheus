//! The skills that come with Prometheus. They are the originals of their makers, read one by one, with their
//! licences, as they were at one commit. Those that are long also have a short form for models on this PC, written
//! for Prometheus. They lie in `core/skills`, and `core/build.rs` packs them.

use super::bundle::{from_zip, Opened};
use super::made;
use crate::problem::Result;
use crate::store::{Needs, NewSkill, Origin, Skill, Store, PRIVATE};
use serde::Deserialize;
use serde_json::json;
use std::sync::LazyLock;

static PACKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/skills.zip"));
/// The list, for people and for the program. See `core/skills/README.md`.
const LIST: &str = include_str!("../../skills/list.json");

/// What the list says about one of them.
#[derive(Deserialize, Clone, Debug)]
pub struct Entry {
    pub name: String,
    /// For the person, in simple words.
    pub about: String,
    /// For a model that decides whether it fits.
    #[serde(default)]
    pub when: String,
    pub maker: String,
    pub icon: String,
    #[serde(default)]
    pub needs: Needs,
    /// It may start by itself.
    #[serde(default)]
    pub alone: bool,
}

pub struct Ready {
    pub entry: Entry,
    pub skill: Opened,
    pub short: Option<String>,
}

/// All of them, in the order of the list.
pub fn all() -> &'static [Ready] {
    static ALL: LazyLock<Vec<Ready>> = LazyLock::new(|| {
        let mut opened = from_zip(PACKED, false).expect("the skills of Prometheus are whole");
        let entries: Vec<Entry> = serde_json::from_str(LIST).expect("the list of skills is whole");
        entries.into_iter().map(|entry| {
            let at = opened.iter().position(|o| o.path == entry.name).unwrap_or_else(|| panic!("{} is missing", entry.name));
            let mut skill = opened.swap_remove(at);
            let short = skill.files.iter().position(|(n, _)| n == "SHORT.md").map(|n| String::from_utf8_lossy(&skill.files.remove(n).1).replace("\r\n", "\n").trim().to_string());
            Ready { entry, skill, short }
        }).collect()
    });
    &ALL
}

impl Ready {
    pub fn to_save(&self) -> NewSkill {
        let e = &self.entry;
        NewSkill {
            name: e.name.clone(),
            about: e.about.clone(),
            when: if e.when.is_empty() { self.skill.read.about.clone() } else { e.when.clone() },
            short: self.short.clone(),
            maker: e.maker.clone(),
            icon: e.icon.clone(),
            needs: e.needs,
            alone: e.alone,
            ..made(&self.skill, Origin::Ready)
        }
    }

    /// The person has it as it is here.
    pub fn is_same(&self, s: &Skill) -> bool {
        s.words == self.skill.read.words && s.short == self.short
    }
}

fn given() -> String {
    format!("{PRIVATE}skills")
}

/// Gives the person those that came with this version, once. What they deleted stays away until they get it again.
pub fn give(store: &Store) -> Result<()> {
    let had: Vec<String> = store.setting(&given())?.and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    let new: Vec<&Ready> = all().iter().filter(|r| !had.contains(&r.entry.name)).collect();
    if new.is_empty() {
        return Ok(());
    }
    let mut save = vec![];
    for r in &new {
        // one of the person's own has this command already
        if store.skill_named(&r.entry.name)?.is_none() {
            save.push(r.to_save());
        }
    }
    store.add_skills(&save)?;
    let names: Vec<&String> = had.iter().chain(new.iter().map(|r| &r.entry.name)).collect();
    store.set_setting(&given(), &json!(names)).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skills::check::{check, is_program};
    use crate::skills::tongue::{put, Here, USE};

    #[test]
    fn all_of_them_are_whole_and_say_what_they_need() {
        assert_eq!(all().len(), 18);
        for r in all() {
            let (e, o) = (&r.entry, &r.skill);
            assert_eq!(o.read.name, e.name);
            assert!(o.files.iter().any(|(n, _)| n.starts_with("LICENSE")), "{} has no licence", e.name);
            assert!(e.alone != o.read.only_by_command || e.name == "caveman", "{}", e.name);
            assert_eq!(e.alone, !e.when.is_empty(), "{}", e.name);
            let c = check(&o.read, &o.files);
            assert!(c.alarms.is_empty(), "{}: {:?}", e.name, c.alarms);
            let short = r.short.as_deref().unwrap();
            assert!(short.chars().count() < 2700, "{}", e.name);
        }
        let docx = all().iter().find(|r| r.entry.name == "docx").unwrap();
        assert!(docx.skill.files.iter().any(|(n, _)| n == "scripts/office/validate.py"));
    }

    #[test]
    fn their_words_name_only_tools_of_ours() {
        let theirs = ["AskUserQuestion", "TodoWrite", "WebFetch", "Skill tool", "superpowers:brainstorming", "CLAUDE_SKILL_DIR"];
        let names: Vec<String> = all().iter().map(|r| r.entry.name.clone()).collect();
        for tools in [&["ask_person", "to_do", "run", "write_file", USE][..], &[]] {
            for r in all() {
                let files: Vec<String> = r.skill.files.iter().map(|f| f.0.clone()).collect();
                for words in [&r.skill.read.words, r.short.as_ref().unwrap()] {
                    let said = put(&r.entry.name, words, &files, None, &Here { tools, skills: &names });
                    assert!(theirs.iter().all(|t| !said.contains(t)), "{}", r.entry.name);
                    assert_eq!(said.contains("Its programs are in"), !tools.is_empty() && files.iter().any(|f| is_program(f)), "{}", r.entry.name);
                }
            }
        }
    }

    /// Looks at the skills in a folder of repositories: SKILLS=/some/folder cargo test -p prometheus-core of_a_folder -- --ignored --nocapture
    #[test]
    #[ignore = "needs a folder of skills"]
    fn skills_of_a_folder() {
        fn look(dir: &std::path::Path) {
            let mut inner: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).collect();
            inner.sort();
            if let Some(own) = inner.iter().find(|p| p.ends_with("SKILL.md")) {
                let mut files = vec![];
                fn all(at: &std::path::Path, from: &std::path::Path, out: &mut Vec<(String, Vec<u8>)>) {
                    for p in std::fs::read_dir(at).unwrap().flatten().map(|e| e.path()) {
                        if p.is_dir() { all(&p, from, out) } else { out.push((p.strip_prefix(from).unwrap().to_string_lossy().into(), std::fs::read(&p).unwrap())) }
                    }
                }
                all(dir, dir, &mut files);
                files.retain(|f| f.0 != "SKILL.md");
                let r = crate::skills::read::read(&String::from_utf8_lossy(&std::fs::read(own).unwrap()), "x");
                let c = check(&r, &files);
                println!("{:<34} {:?} {:?} {} letters", r.name, c.needs, c.notes, r.words.len());
                c.alarms.iter().for_each(|a| println!("    {} {}: {}", a.what, a.file, a.line));
                return;
            }
            inner.iter().filter(|p| p.is_dir() && !p.ends_with(".git") && !p.ends_with("node_modules")).for_each(|p| look(p));
        }
        look(std::path::Path::new(&std::env::var("SKILLS").unwrap()));
    }
}
