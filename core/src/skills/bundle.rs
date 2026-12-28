//! What a zip, a repository or a single file holds of skills. Everything is looked at in memory, and nothing is run
//! or written. Anything can be in such a file, so what counts is what really comes out of it.

use super::read::{command, read, Read as Words};
use crate::problem::{Problem, Result};
use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use zip::ZipArchive;

/// How many files and letters one skill may bring, how large one of them may be, and how many skills are listed.
const FILES: usize = 400;
const LARGEST: u64 = 12 << 20;
const ONE: u64 = 6 << 20;
const SKILLS: usize = 400;
/// All that is taken out of one zip.
const ALL: u64 = 120 << 20;
const ENTRIES: usize = 60_000;

/// One skill, complete.
#[derive(Clone, Debug, PartialEq)]
pub struct Opened {
    /// Its folder in the zip or repository, "" for the top.
    pub path: String,
    pub read: Words,
    /// Everything but its SKILL.md.
    pub files: Vec<(String, Vec<u8>)>,
}

fn broken(e: impl std::fmt::Display) -> Problem {
    Problem::new("skill_file_damaged").detail(e.to_string())
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(p, _)| p)
}

fn last(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Whether a file lies in a folder, at any depth. "" holds all of them.
fn within(file: &str, folder: &str) -> bool {
    folder.is_empty() || file.strip_prefix(folder).is_some_and(|r| r.starts_with('/'))
}

pub(super) fn safe(name: &str) -> bool {
    let odd = |p: &str| p.is_empty() || p == "." || p == ".." || p.ends_with(['.', ' ']) || p.contains([':', '<', '>', '|', '?', '*', '"', '\0']);
    !name.starts_with('/') && !name.split('/').any(odd)
}

/// What programs and computers leave behind.
fn litter(name: &str) -> bool {
    name.split('/').any(|p| [".git", "node_modules", "__pycache__", "__MACOSX", ".venv"].contains(&p)) || [".DS_Store", "Thumbs.db", "desktop.ini"].contains(&last(name)) || name.ends_with(".pyc")
}

/// One file that is a skill by itself: a SKILL.md, or notes in Markdown.
pub fn from_text(name: &str, text: &str) -> Result<Vec<Opened>> {
    let stem = last(name).rsplit_once('.').map_or(name, |(s, _)| s);
    let read = read(text, if stem.eq_ignore_ascii_case("skill") { "skill" } else { stem });
    if read.words.is_empty() { Err(Problem::new("skill_none")) } else { Ok(vec![Opened { path: String::new(), read, files: vec![] }]) }
}

/// Every skill in a zip. `top` when all of it lies in one folder that says nothing, as in the zips of GitHub.
pub fn from_zip(data: &[u8], top: bool) -> Result<Vec<Opened>> {
    let mut zip = ZipArchive::new(Cursor::new(data)).map_err(broken)?;
    if zip.len() > ENTRIES {
        return Err(Problem::new("skill_too_big"));
    }
    // name, place in the zip and size
    let mut all: BTreeMap<String, (usize, u64)> = BTreeMap::new();
    for n in 0..zip.len() {
        let e = zip.by_index_raw(n).map_err(broken)?;
        let Ok(name) = e.name().map(|n| n.replace('\\', "/")) else { continue };
        if e.is_dir() || name.ends_with('/') || e.is_symlink() || e.encrypted() {
            continue;
        }
        let name = if top { name.split_once('/').map_or("", |(_, r)| r).to_string() } else { name };
        if safe(&name) && !litter(&name) {
            all.insert(name, (n, e.size()));
        }
    }
    let homes: Vec<(String, String)> = all.keys().filter(|n| last(n).eq_ignore_ascii_case("SKILL.md")).map(|n| (parent(n).to_string(), n.clone())).take(SKILLS).collect();
    let mut left = ALL;
    let mut take = |n: usize, most: u64| -> Result<Option<Vec<u8>>> {
        let mut out = vec![];
        // what comes out counts, not what the zip says about itself
        zip.by_index(n).map_err(broken)?.take(most + 1).read_to_end(&mut out).map_err(broken)?;
        left = left.checked_sub(out.len() as u64).ok_or_else(|| Problem::new("skill_too_big"))?;
        Ok((out.len() as u64 <= most).then_some(out))
    };
    let mut out: Vec<Opened> = vec![];
    for (home, own) in &homes {
        let Some(text) = take(all[own].0, ONE)? else { continue };
        let words = read(&String::from_utf8_lossy(&text), if home.is_empty() { "skill" } else { last(home) });
        if words.words.is_empty() {
            continue;
        }
        let mut files: Vec<(String, Vec<u8>)> = vec![];
        let mut size = 0;
        for (name, (n, said)) in all.range(home.clone()..) {
            // what belongs to a skill in a folder of this one is not a part of it
            let other = homes.iter().any(|(h, _)| h != home && within(h, home) && within(name, h));
            if name == own || other || !within(name, home) {
                continue;
            }
            let short = if home.is_empty() { name.clone() } else { name[home.len() + 1..].to_string() };
            // at the top of a repository stands much that has nothing to do with the skill
            let meant = !home.is_empty() || ["scripts/", "references/", "assets/"].iter().any(|f| short.starts_with(f)) || last(&short).to_uppercase().starts_with("LICENSE") || text_names(&words.words, &short);
            if !meant {
                continue;
            }
            size += said;
            if files.len() >= FILES || size > LARGEST {
                return Err(Problem::new("skill_too_big").app(&words.name));
            }
            files.extend(take(*n, ONE)?.map(|data| (short, data)));
        }
        out.push(Opened { path: home.clone(), read: words, files });
    }
    // some packs hold the same skill several times, for several programs
    let mut one: Vec<Opened> = vec![];
    for s in out {
        match one.iter_mut().find(|o| o.read.name == s.read.name) {
            Some(o) if (s.files.len(), s.path.contains("/.") || s.path.starts_with('.')) < (o.files.len(), o.path.contains("/.") || o.path.starts_with('.')) && s.read.words == o.read.words && !o.path.is_empty() => *o = s,
            Some(_) => {}
            None => one.push(s),
        }
    }
    if one.is_empty() { Err(Problem::new("skill_none")) } else { Ok(one) }
}

fn text_names(words: &str, file: &str) -> bool {
    words.contains(&format!("({file})")) || words.contains(&format!("./{file}")) || words.contains(&format!("`{file}`"))
}

/// Those a link means: one folder, or one name. All of them when it names neither.
pub fn meant<'a>(all: &'a [Opened], path: &str, name: &str) -> Vec<&'a Opened> {
    let wanted = command(name);
    all.iter().filter(|s| within(&s.path, path) || s.path == path).filter(|s| wanted.is_empty() || s.read.name == wanted || command(last(&s.path)) == wanted).collect()
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use std::io::Write;

    pub fn zip(files: &[(&str, &str)]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
        for (name, text) in files {
            z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(text.as_bytes()).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    #[test]
    fn every_skill_of_a_repository_is_found_with_its_own_files() {
        let z = zip(&[
            ("pack-1/README.md", "about"), ("pack-1/skills/a/SKILL.md", "---\nname: a\ndescription: A\n---\nDo a."), ("pack-1/skills/a/scripts/x.py", "print(1)"), ("pack-1/skills/a/deep/b/SKILL.md", "Do b."),
            ("pack-1/skills/a/deep/b/b.md", "more"), ("pack-1/skills/ab/SKILL.md", "Do ab."), ("pack-1/skills/a/node_modules/x/y.js", "x"), ("pack-1/skills/a/../../evil.md", "x"), ("pack-1/empty/SKILL.md", ""),
        ]);
        let all = from_zip(&z, true).unwrap();
        let mut seen: Vec<(&str, &str, Vec<&str>)> = all.iter().map(|s| (s.path.as_str(), s.read.name.as_str(), s.files.iter().map(|(n, _)| n.as_str()).collect())).collect();
        seen.sort();
        assert_eq!(seen, [("skills/a", "a", vec!["scripts/x.py"]), ("skills/a/deep/b", "b", vec!["b.md"]), ("skills/ab", "ab", vec![])]);
        assert_eq!(meant(&all, "skills/a", "").len(), 2);
        assert_eq!(meant(&all, "", "AB")[0].path, "skills/ab");
        assert!(meant(&all, "skills", "c").is_empty());
    }

    #[test]
    fn a_skill_at_the_top_brings_only_what_it_names() {
        let z = zip(&[("h/SKILL.md", "---\nname: h\n---\nSee [more](more.md)."), ("h/more.md", "m"), ("h/tests/t.py", "t"), ("h/LICENSE", "MIT"), ("h/references/r.md", "r")]);
        let all = from_zip(&z, true).unwrap();
        assert_eq!(all[0].files.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["LICENSE", "more.md", "references/r.md"]);
        assert_eq!(from_zip(b"no zip", false).unwrap_err().code, "skill_file_damaged");
        assert_eq!(from_zip(&zip(&[("a.md", "x")]), false).unwrap_err().code, "skill_none");
    }

    #[test]
    fn notes_alone_are_a_skill_too() {
        assert_eq!(from_text("Weekend trip.md", "Ask how I travel.").unwrap()[0].read.name, "weekend-trip");
        assert_eq!(from_text("SKILL.md", " ").unwrap_err().code, "skill_none");
    }
}
