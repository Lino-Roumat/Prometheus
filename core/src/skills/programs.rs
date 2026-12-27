//! The programs a skill brings. They run like those the coding agent writes: in the project's folder, inside the
//! fence, without internet unless the person allows it. And the person is asked each time, because somebody else
//! wrote them. While an answer works, they lie in the project under `.skills`, and afterwards they are gone again.

use super::tongue::PLACE;
use crate::problem::{Problem, Result};
use crate::store::{Skill, Store};
use regex::Regex;
use std::fs;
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

pub fn found(store: &Store, names: &[String]) -> Result<Vec<Skill>> {
    let all: Vec<Option<Skill>> = names.iter().map(|n| store.skill_named(n)).collect::<Result<_>>()?;
    Ok(all.into_iter().flatten().filter(|s| s.on && !s.files.is_empty()).collect())
}

/// Says that the folder is ours, and keeps git away from it.
const MARK: &str = "# Prometheus puts skills here while it works, and takes them away again\n*\n";

fn ours(all: &Path) -> bool {
    all.symlink_metadata().is_ok_and(|m| m.is_dir()) && fs::read_to_string(all.join(".gitignore")).is_ok_and(|t| t == MARK)
}

/// The project has something of its own at the place of the skills. That is never touched.
pub fn taken(root: &Path) -> bool {
    let all = root.join(PLACE);
    all.symlink_metadata().is_ok() && !ours(&all)
}

/// Puts a skill into the project, as it is saved. What an earlier step put there goes, so nobody can have changed it.
pub fn place(store: &Store, skill: &Skill, root: &Path) -> Result<()> {
    let all = root.join(PLACE);
    if taken(root) {
        return Err(Problem::new("files").detail(format!("{PLACE} is not ours")));
    }
    fs::create_dir_all(&all)?;
    fs::write(all.join(".gitignore"), MARK)?;
    let home = all.join(&skill.name);
    if let Ok(m) = home.symlink_metadata() {
        if m.is_dir() { fs::remove_dir_all(&home)? } else { fs::remove_file(&home)? }
    }
    fs::create_dir_all(&home)?;
    fs::write(home.join("SKILL.md"), super::read::write(&skill.name, &skill.about, &skill.words, false))?;
    for (name, data) in store.skill_files(&skill.id)? {
        let to = home.join(&name);
        // names were checked when it was opened
        if let Some(parent) = to.parent().filter(|_| to.starts_with(&home)) {
            fs::create_dir_all(parent)?;
            fs::write(to, data)?;
        }
    }
    Ok(())
}

/// The answer is over.
pub fn clear(root: &Path) {
    let all = root.join(PLACE);
    if ours(&all) {
        let _ = fs::remove_dir_all(&all);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_of_the_person_is_never_touched() {
        let root = std::env::temp_dir().join(format!("prometheus-{}", uuid::Uuid::new_v4()));
        let own = root.join(PLACE);
        fs::create_dir_all(&own).unwrap();
        for ignore in [None, Some("*\n")] {
            if let Some(text) = ignore {
                fs::write(own.join(".gitignore"), text).unwrap();
            }
            fs::write(own.join("mine.md"), "mine").unwrap();
            clear(&root);
            assert!(taken(&root) && own.join("mine.md").exists());
        }
        fs::write(own.join(".gitignore"), MARK).unwrap();
        assert!(!taken(&root));
        clear(&root);
        assert!(!own.exists() && !taken(&root));
        fs::remove_dir_all(&root).unwrap();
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
