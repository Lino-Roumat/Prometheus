//! Decide once from the person's request. Model output, skill instructions and Max's
//! internal editing passes cannot grant permissions or turn a review into an edit.
use crate::store::{Message, Step, StepState, ANSWERS};
use regex::Regex;
use std::sync::LazyLock;

pub fn requested(history: &[Message]) -> bool {
    history.iter().rev().filter(|m| m.role == "user" && m.written_by.as_deref() != Some(ANSWERS))
        .find(|m| !continuation(&m.body))
        .is_some_and(|m| review(&m.body) || m.skill.as_ref().is_some_and(|s| review(&s.name)))
}

// A request to continue inherits the last task, including its read-only limit.
pub(super) fn continuation(words: &str) -> bool {
    static AGAIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)^(?:please[ ,]+)?(?:continue|go on|keep going|resume|retry|try again|pick up|poursuis|continuez|reprends|réessaie)(?: (?:the |my |this |your )?(?:last |previous |interrupted )?(?:task|work|request|la tâche|le travail))?(?: (?:from )?where (?:you|we) (?:left off|stopped))?(?:,? please)?[.!?…]*$"
    ).unwrap());
    AGAIN.is_match(words.trim())
}

fn review(question: &str) -> bool {
    static LOOK: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)\b(reviews?|audits?|auditer|audite[rz]?|auditing|reviewing|inspect|inspecte[rz]?|examine[rz]?|analy[sz]e (this |the |my )?(code|files?|folder|changes)|revise le code|revue|relis|relire|read[ -]only|lecture seule|look over|look for (bugs|mistakes)|check .{0,80} for (bugs|errors|mistakes)|no (edits|changes)|without (editing|changing|modifying)|(?:do not|don['’]t) (edit|change|modify|write)|ne (?:change|modifie) rien)\b"
    ).unwrap());
    // An example tool call may include a PR title or file content called "Review".
    let words = question.trim_start().strip_prefix("Use:").map_or(question, |args| args.split('{').next().unwrap_or(args));
    // A follow-up may refer to a past review while requesting a new edit.
    static PAST: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)\b(?:from|after|based on) (?:the |your |our )(?:last |previous )?(?:review|audit)\b"
    ).unwrap());
    let words = PAST.replace_all(words, " ");
    crate::github::intent::audit(&words) || LOOK.is_match(&words)
}

// An allowlist, including when a model asks for a tool it was never offered.
// No commands (even tests can write), delayed kits, delegation or skill programs.
pub fn allowed(name: &str) -> bool {
    matches!(name, "list_files" | "find_text" | "read_file" | "show_project_file" |
        "list_repositories" | "list_github" | "read_github" | "use_skill")
}

pub fn read(s: &Step) -> bool {
    matches!(s.tool.as_str(), "read_file" | "show_project_file") && s.state == StepState::Done
        && s.shown["from"].is_number() && s.shown["bytes"].as_u64().unwrap_or(0) > 0
}

fn label(name: &str) -> String {
    format!("`{}`", name.replace(|c: char| c.is_control() || c == '`', "�"))
}

/// Only persisted tool outcomes count. A filename in a listing, search or proposed
/// call says nothing about how much of that file was returned.
pub fn report(steps: &[Step]) -> String {
    let mut lines = vec![];
    let (mut reads, mut readmes) = (0, 0);
    for s in steps.iter().filter(|s| s.shown["reused"] != true) {
        let v = &s.shown;
        let done = s.state == StepState::Done;
        match s.tool.as_str() {
            "read_file" | "show_project_file" => {
                let name = v["path"].as_str().or(v["name"].as_str()).unwrap_or("unknown file");
                let path = label(name);
                if read(s) {
                    reads += 1;
                    if name.rsplit(['/', '\\']).next().unwrap_or("").split('.').next().unwrap_or("").eq_ignore_ascii_case("readme") {
                        readmes += 1;
                    }
                    let mut line = format!("{path} · lines {}–{} of {}", v["from"], v["to"], v["of"]);
                    if v["partialLine"] == true {
                        line += &format!(" · partial line, bytes {}–{} of the text", v["startByte"], v["endByte"]);
                    }
                    lines.push(line);
                } else {
                    lines.push(format!("{path} · {}", if done { "no new text returned" } else { "read unsuccessful" }));
                }
            }
            "read_github" if !done => lines.push("GitHub read unsuccessful".into()),
            "read_github" => {
                let who = v["number"].as_u64().map_or("main".into(), |n| format!("#{n}"));
                match v["part"].as_str() {
                    Some("checks") => {
                        let checks = v["checks"].as_array().into_iter().flatten().filter_map(|c| c.as_str()).map(label).collect::<Vec<_>>();
                        lines.push(format!("GitHub {who} · existing checks only · {} total, {} failed, {} waiting, {} incomplete", v["count"], v["failed"], v["waiting"], v["incomplete"]));
                        if !checks.is_empty() { lines.push(checks.join(", ")); }
                    }
                    Some("changes") => {
                        let patches = v["patches"].as_array().into_iter().flatten().map(|p| {
                            let mut section = label(p["path"].as_str().unwrap_or(""));
                            for range in p["hunks"].as_array().into_iter().flatten().filter_map(|r| r.as_str()) {
                                section.push(' ');
                                section += &label(range);
                            }
                            if p["cut"] == true { section += " (truncated)"; }
                            section
                        }).collect::<Vec<_>>();
                        lines.push(format!("GitHub {who} · {}", if patches.is_empty() { "no patch text returned".into() } else { format!("diff excerpts for {}", patches.join(", ")) }));
                    }
                    _ => lines.push(format!("GitHub {who} · discussion")),
                }
            }
            "find_text" if done => lines.push(format!("Search · {} matches, excerpts only", v["count"])),
            "use_skill" if done => lines.push(format!("Skill instructions · {}", label(v["skill"].as_str().unwrap_or("")))),
            "max" => (),
            name if !allowed(name) && !done => lines.push(format!("Blocked {} in read-only mode", label(name))),
            name if !done => lines.push(format!("{} unsuccessful", label(name))),
            _ => (),
        }
    }
    let gap = if reads == 0 { "No file contents read with file tools." }
        else if reads == readmes { "Only README text read with file tools. Source files remain unchecked." }
        else { "Files and sections outside these reads remain unverified." };
    let mut out = format!("\n\n---\n\n**Read-only review · tool activity**\n\n{gap} No project tests run.\n");
    for line in lines { out += &format!("\n- {line}"); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_continuation_inherits_the_previous_question() {
        for q in ["Continue.", "Please resume the interrupted task", "Pick up where you left off.", "Reprends le travail", "Retry!"] {
            assert!(continuation(q), "{q}");
        }
        for q in ["Apply my fix", "Continue and edit foo", "Retry sending the PR"] {
            assert!(!continuation(q), "{q}");
        }
    }

    #[test]
    fn reviews_and_commands() {
        for q in ["In review mode", "Review PR #3", "/requesting-code-review file.py", "Look over shop.py", "Audit", "Analyse ce projet", "En lecture seule", "Don't edit anything"] {
            assert!(review(q), "{q}");
        }
        for q in ["Preview this page", "Update the repository", "Apply the proposed fix", "Fix the issues from your review", "Use: open_pull_request {\"title\":\"Review\"}"] {
            assert!(!review(q), "{q}");
        }
    }
}
