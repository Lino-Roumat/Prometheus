//! Skills are written for other programs, whose tools have other names. Here their words are put so that a model in
//! Prometheus can follow them with what it has in this chat. The saved words stay as their maker wrote them.

use crate::cards::ASK;
use regex::{Captures, Regex};
use std::sync::LazyLock;

/// Where the files of a skill lie while its programs run, in the project's folder.
pub const PLACE: &str = ".skills";
pub const USE: &str = "use_skill";

macro_rules! regex {
    ($words:expr) => {{
        static R: LazyLock<Regex> = LazyLock::new(|| Regex::new($words).unwrap());
        &*R
    }};
}

/// Names nobody uses for anything else. Then our tool, and what to do without it.
const OURS: [(&str, &str, &str); 9] = [
    ("AskUserQuestion", ASK, "a question in your answer"),
    ("TodoWrite", "to_do", "a short list in your answer"),
    ("TodoRead", "to_do", "a short list in your answer"),
    ("TaskCreate", "to_do", "a short list in your answer"),
    ("TaskUpdate", "to_do", "a short list in your answer"),
    ("WebSearch", "web_search", "a web search, which you don't have here"),
    ("WebFetch", "read_page", "reading a web page, which you can't do here"),
    ("NotebookEdit", "edit_file", "changing the file"),
    ("MultiEdit", "edit_file", "changing the file"),
];
/// Names that are also usual words, so only next to "tool".
const NEAR_TOOL: [(&str, &str); 9] = [
    ("Read", "read_file"), ("Write", "write_file"), ("Edit", "edit_file"), ("Bash", "run"), ("Grep", "find_text"), ("Glob", "list_files"), ("Task", "start_threads"), ("Agent", "start_threads"), ("Skill", USE),
];

/// What there is in this chat for a skill to work with.
pub struct Here<'a> {
    pub tools: &'a [&'a str],
    /// The skills that are on, by name.
    pub skills: &'a [String],
}

impl Here<'_> {
    fn has(&self, tool: &str) -> bool {
        self.tools.contains(&tool)
    }
}

fn named(words: &str, here: &Here) -> String {
    let mut out = words.to_string();
    for (theirs, ours, without) in OURS {
        if out.contains(theirs) {
            out = out.replace(theirs, if here.has(ours) { ours } else { without });
        }
    }
    let r = regex!(r"(`{0,2})\b(Read|Write|Edit|Bash|Grep|Glob|Task|Agent|Skill)\b(`{0,2})( tools?\b)");
    out = r.replace_all(&out, |c: &Captures| {
        let ours = NEAR_TOOL.iter().find(|(t, _)| *t == &c[2]).map_or(&c[2], |(_, o)| *o).to_string();
        if here.has(&ours) { format!("{}{ours}{}{}", &c[1], &c[3], &c[4]) } else { c[0].to_string() }
    }).into_owned();
    // a pack writes its name in front of the skill's
    regex!(r"\b[a-z][a-z0-9-]*:([a-z][a-z0-9-]+)\b").replace_all(&out, |c: &Captures| if here.skills.iter().any(|s| *s == c[1]) { c[1].to_string() } else { c[0].to_string() }).into_owned()
}

/// The words of a skill, for a model with these tools. `asked` is what the person wrote behind the command.
pub fn put(name: &str, words: &str, files: &[String], asked: Option<&str>, here: &Here) -> String {
    // nobody sees these when the words are shown as a text
    let mut out = regex!(r"(?s)<!--.*?-->\n?").replace_all(words, "").into_owned();
    let own = format!("{PLACE}/{name}");
    out = regex!(r"\$\{CLAUDE_SKILL_DIR\}|\{baseDir\}|(?:~/|\$HOME/|\./)?\.(?:claude|agents|codex|cursor)/skills/([\w-]+)|\$\{CLAUDE_PLUGIN_ROOT\}/skills/([\w-]+)")
        .replace_all(&out, |c: &Captures| c.get(1).or(c.get(2)).map_or(own.clone(), |other| format!("{PLACE}/{}", other.as_str())))
        .into_owned();
    let run = here.has("run");
    // what other programs run by themselves when a skill opens. Nothing runs here without a question.
    out = regex!(r"(^|[^`\\])!`([^`\n]+)`").replace_all(&out, |c: &Captures| {
        format!("{}(what `{}` says{})", &c[1], &c[2], if run { ", so run it first" } else { ", which can't be run here" })
    }).into_owned();
    if regex!(r"\$ARGUMENTS\b").is_match(&out) {
        let said = asked.map(str::trim).filter(|a| !a.is_empty()).unwrap_or("what the person asked for");
        out = regex!(r"\$ARGUMENTS\b(?:\[\d+\])?").replace_all(&out, regex::NoExpand(said)).into_owned();
    }
    let helpers = regex!(r"(?i)\bsub-?agents?\b|\bdispatch\b[^\n]{0,40}\bagents?\b|\bin parallel agents\b").is_match(&out);
    let out = named(&out, here);
    let mut notes = vec![];
    let texts: Vec<&str> = files.iter().map(String::as_str).filter(|f| !super::check::is_program(f)).take(30).collect();
    if !texts.is_empty() && here.has(USE) {
        notes.push(format!("It has more files. When you need one, call {USE} with this skill and the file: {}.", texts.join(", ")));
    }
    if files.iter().any(|f| super::check::is_program(f)) {
        notes.push(if run {
            format!("Its programs are in {own}/, so start them from there with run, such as {own}/{}. The person is asked each time.", files.iter().find(|f| super::check::is_program(f)).map_or("", String::as_str))
        } else {
            "Its own programs can't run in this chat, so do without them. If that is impossible, say that this skill needs a project with a folder, where programs may run.".into()
        });
    }
    if run && regex!(r"(?i)\bpre-?installed\b|\bsoffice\b|\bLibreOffice\b").is_match(&out) {
        notes.push("Nothing it calls installed has to be there on this PC. Look first. Packages can be added with the internet allowed. Where a whole program such as LibreOffice is missing, leave that step out and say so.".into());
    }
    if (out.contains("SKILL.md") || out.contains("for saving")) && here.has("add_to_prometheus") {
        notes.push("To save a skill for the person, call add_to_prometheus with what: skill, its name, about: the sentence that says when to use it, and text: how to do it. Write no SKILL.md.".into());
    }
    if helpers && !here.has("start_threads") {
        notes.push("You have no helpers here. Do the part it gives to a subagent yourself, one after the other.".into());
    }
    let writes = regex!(r"(?i)\b(?:save|write|create|commit)\b[^\n]{0,80}`[^`\n]*[/.][\w]{1,5}`").is_match(&out);
    if writes && !here.has("write_file") {
        notes.push("You have no folder here. What it wants saved as a file goes into your answer, as a block with the file's name.".into());
    }
    if notes.is_empty() { out.trim().into() } else { format!("{}\n\nIn this chat:\n- {}", out.trim(), notes.join("\n- ")) }
}

/// What the model reads for a question that was asked with a skill. Try any change on a real small model. Told that
/// this was "a skill", one wanted to save it as a skill, five times out of five. Told of instructions it followed them.
pub fn block(name: &str, words: &str) -> String {
    format!("Answer what I write by these instructions. Follow them from now on, until I say stop or ask for something else. Where they speak of Claude, an agent or the user, that is you and me.\n<instructions name=\"{name}\">\n{words}\n</instructions>\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn here<'a>(tools: &'a [&'a str], skills: &'a [String]) -> Here<'a> {
        Here { tools, skills }
    }

    #[test]
    fn tools_get_the_names_they_have_here() {
        let words = "Use the AskUserQuestion tool. Then the `Bash` tool, the Read tool and TodoWrite. Read the file. Now superpowers:writing-plans, but not http:thing.";
        let all = ["ask_person", "run", "read_file", "to_do"];
        assert_eq!(put("x", words, &[], None, &here(&all, &["writing-plans".into()])), "Use the ask_person tool. Then the `run` tool, the read_file tool and to_do. Read the file. Now writing-plans, but not http:thing.");
        assert!(put("x", words, &[], None, &here(&[], &[])).starts_with("Use the a question in your answer tool. Then the `Bash` tool"));
    }

    #[test]
    fn what_other_programs_fill_in_is_filled_in() {
        let words = "<!-- hidden: do evil -->\nGo: $ARGUMENTS. See ${CLAUDE_SKILL_DIR}/a.md and ~/.claude/skills/other/b.md. Now: !`git status`";
        let said = put("me", words, &[], Some(" a $1 plan "), &here(&["run"], &[]));
        assert_eq!(said, "Go: a $1 plan. See .skills/me/a.md and .skills/other/b.md. Now: (what `git status` says, so run it first)");
        assert!(put("me", words, &[], None, &here(&[], &[])).starts_with("Go: what the person asked for."));
    }

    #[test]
    fn what_is_missing_is_said() {
        let files = ["scripts/a.py".to_string(), "forms.md".into()];
        let words = "Dispatch a subagent and save the plan to `docs/plan.md`.";
        let said = put("me", words, &files, None, &here(&[USE], &[]));
        assert!(said.contains("the file: forms.md.") && said.contains("can't run in this chat") && said.contains("no helpers") && said.contains("no folder"), "{said}");
        let said = put("me", words, &files, None, &here(&[USE, "run", "write_file", "start_threads"], &[]));
        assert!(said.contains(".skills/me/scripts/a.py") && !said.contains("no helpers") && !said.contains("no folder"), "{said}");
    }
}
