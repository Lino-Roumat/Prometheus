//! Reading a skill the way its maker wrote it: a head with fields between two lines of "---", then the words. The
//! format is an open one (agentskills.io), with a few more fields that Claude Code knows. Heads are often not quite
//! right, so this takes what it can and never refuses one for a field it doesn't know.

use std::collections::BTreeMap;

/// The longest name and description the format allows.
const NAME: usize = 64;
const ABOUT: usize = 1024;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Read {
    pub name: String,
    pub about: String,
    /// More about when to use it.
    pub when: String,
    /// Everything after the head.
    pub words: String,
    pub maker: Option<String>,
    /// Its maker wants it to start only by its command.
    pub only_by_command: bool,
    /// It brings things that should start by themselves at fixed moments.
    pub hooks: bool,
    /// The tools it says it needs.
    pub tools: String,
}

/// Without the quotes around it.
fn bare(value: &str) -> String {
    let v = value.trim();
    for q in ['"', '\''] {
        if let Some(inner) = v.strip_prefix(q).and_then(|v| v.strip_suffix(q)) {
            return if q == '"' { inner.replace("\\\"", "\"").replace("\\n", "\n").replace("\\\\", "\\") } else { inner.replace("''", "'") };
        }
    }
    v.into()
}

/// The fields of a head. Those of a group, such as `metadata`, are named with it, as in `metadata.author`.
fn fields(head: &str) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    let mut lines = head.lines().peekable();
    let mut group = String::new();
    while let Some(line) = lines.next() {
        let deep = line.len() - line.trim_start().len();
        let text = line.trim();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        if let Some(item) = text.strip_prefix("- ") {
            // one of a list
            let all = out.entry(group.clone()).or_default();
            all.push_str(if all.is_empty() { "" } else { ", " });
            all.push_str(&bare(item));
            continue;
        }
        let Some((key, value)) = text.split_once(':') else { continue };
        let key = key.trim().trim_matches(['"', '\'']).to_lowercase();
        let name = if deep > 0 && !group.is_empty() { format!("{group}.{key}") } else { key };
        let value = value.trim();
        if deep == 0 {
            group.clone_from(&name);
        }
        let between = if value.starts_with('|') { '\n' } else { ' ' };
        let mut whole = if value.starts_with(['>', '|']) { String::new() } else { value.to_string() };
        if !value.is_empty() {
            // the lines below that belong to it stand further in
            while let Some(next) = lines.peek().filter(|l| l.trim().is_empty() || l.len() - l.trim_start().len() > deep) {
                whole.push(between);
                whole.push_str(next.trim());
                lines.next();
            }
        }
        out.insert(name, bare(&whole));
    }
    out
}

/// A command: small letters, numbers and "-".
pub fn command(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().trim_start_matches('/').to_lowercase().chars() {
        let plain = match c {
            'à'..='å' => "a",
            'æ' => "ae",
            'ç' => "c",
            'è'..='ë' => "e",
            'ì'..='ï' => "i",
            'ñ' => "n",
            'ò'..='ö' | 'ø' => "o",
            'ù'..='ü' => "u",
            'ý' | 'ÿ' => "y",
            'ß' => "ss",
            'œ' => "oe",
            _ => "",
        };
        if !plain.is_empty() {
            out.push_str(plain);
        } else if c.is_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') && c != '\'' && c != '’' {
            out.push('-');
        }
    }
    out.chars().take(NAME).collect::<String>().trim_matches('-').into()
}

fn one_line(text: &str, most: usize) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(most).collect()
}

/// `named` is what it is called when it doesn't say so itself: its folder, or its file.
pub fn read(text: &str, named: &str) -> Read {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let parts = text.trim_start().strip_prefix("---\n").and_then(|t| t.split_once("\n---").map(|(head, rest)| (head, rest.split_once('\n').map_or("", |(_, r)| r))));
    let (head, words) = parts.unwrap_or(("", &text));
    let f = fields(head);
    let get = |name: &str| f.get(name).cloned().unwrap_or_default();
    let yes = |name: &str| f.get(name).map(|v| v.to_lowercase() == "true");
    let name = Some(command(&get("name"))).filter(|n| !n.is_empty()).unwrap_or_else(|| command(named));
    let first = || words.lines().map(|l| l.trim().trim_start_matches('#').trim()).find(|l| !l.is_empty()).unwrap_or("").to_string();
    let about = Some(get("description")).filter(|d| !d.trim().is_empty()).unwrap_or_else(first);
    let maker = ["metadata.author", "author"].iter().map(|n| get(n)).find(|a| !a.is_empty());
    Read {
        name: if name.is_empty() { "skill".into() } else { name },
        about: one_line(&about, ABOUT),
        when: one_line(&get("when_to_use"), ABOUT),
        words: words.trim().into(),
        maker: maker.map(|m| one_line(&m, 60)),
        only_by_command: yes("disable-model-invocation") == Some(true),
        hooks: f.keys().any(|k| k == "hooks" || k.starts_with("hooks.")),
        tools: get("allowed-tools"),
    }
}

/// The same again as a file, for another program or another person.
pub fn write(name: &str, about: &str, words: &str, only_by_command: bool) -> String {
    let about = serde_json::to_string(about).unwrap_or_default();
    let only = if only_by_command { "disable-model-invocation: true\n" } else { "" };
    format!("---\nname: {name}\ndescription: {about}\n{only}---\n\n{}\n", words.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heads_are_read_however_they_were_written() {
        let r = read("---\nname: grill-me\ndescription: Asks: hard questions, \"all\" of them.\ndisable-model-invocation: true\n---\n\nBegin.\n", "x");
        assert_eq!((r.name.as_str(), r.about.as_str(), r.words.as_str(), r.only_by_command), ("grill-me", "Asks: hard questions, \"all\" of them.", "Begin.", true));
        let r = read("---\r\nname: \"Cave Man\"\r\ndescription: >\r\n  Terse voice:\r\n  answer first.\r\n\r\n  Stays on.\r\nmetadata:\r\n  version: '5'\r\n  author: Julius\r\nhooks:\r\n  Stop:\r\n    - run: x\r\n---\r\nWords\r\n", "x");
        assert_eq!((r.name.as_str(), r.about.as_str(), r.maker.as_deref(), r.hooks), ("cave-man", "Terse voice: answer first. Stays on.", Some("Julius"), true));
        let r = read("---\ndescription: |\n  One\n  two\nallowed-tools:\n  - Read\n  - Bash(git *)\nname: 'it''s'\n---\n# T", "x");
        assert_eq!((r.name.as_str(), r.about.as_str(), r.tools.as_str()), ("its", "One two", "Read, Bash(git *)"));
        let r = read("# Tidy a text\n\nMake it short.", "My Notes");
        assert_eq!((r.name.as_str(), r.about.as_str(), r.words.starts_with("# Tidy")), ("my-notes", "Tidy a text", true));
        assert_eq!(read("", "!!").name, "skill");
        assert_eq!(read("---\nname: x\n---", "y").words, "");
    }

    #[test]
    fn a_name_becomes_a_command() {
        for (name, is) in [("Weekend trip", "weekend-trip"), ("/Été à Rome!", "ete-a-rome"), ("a__b--c", "a-b-c"), ("Größe", "grosse"), ("L'été", "lete"), ("旅行", "旅行")] {
            assert_eq!(command(name), is);
        }
        assert_eq!(command(&"a".repeat(90)).len(), NAME);
    }

    #[test]
    fn what_was_written_is_read_again() {
        let text = write("trip", "When I ask: \"plan a trip\"", "1. Ask.\n2. Plan.", true);
        let r = read(&text, "x");
        assert_eq!((r.name.as_str(), r.about.as_str(), r.words.as_str(), r.only_by_command), ("trip", "When I ask: \"plan a trip\"", "1. Ask.\n2. Plan.", true));
    }
}
