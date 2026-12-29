//! Decide once from the person's request. Model output, skill instructions and Max's
//! internal editing passes cannot grant permissions or turn a review into an edit.
use super::wishes::{self, Wish};
use crate::store::{Message, Step, StepState, ANSWERS, JOB, QUESTIONS, REPLY, RESULTS};
use regex::Regex;
use std::sync::LazyLock;

/// Reconstruct the active mode from the saved branch, including after a restart. Questions and "continue" inherit the
/// review. Only the person ends it: by asking for a change, with the button (`Message::allows`), or with their yes to
/// a job that another chat gives this one.
pub fn requested(history: &[Message], project: bool) -> bool {
    for (n, m) in history.iter().enumerate().rev().filter(|(_, m)| says(m)) {
        if m.allows {
            return false;
        }
        if m.skill.as_ref().is_some_and(|s| wishes::named(&s.name)) {
            return true;
        }
        match wishes::wish(&m.body, project) {
            Wish::Review => return true,
            Wish::Change => return false,
            // The person said yes to a job that ends it (`ends`), and a chat that only reads gives none.
            Wish::Neither if m.written_by.as_deref() == Some(JOB) && !continuation(&m.body) => return false,
            Wish::Neither if m.written_by.is_none() && wishes::agrees(&m.body) && offered(&history[..n]) => return false,
            Wish::Neither => {}
        }
    }
    false
}

/// Whether this job would let a chat change things that only reads until now.
pub fn ends(history: &[Message], job: &str) -> bool {
    requested(history, true) && wishes::wish(job, true) != Wish::Review && !continuation(job)
}

/// Answers to cards, the results of threads and what those ask say nothing about it.
pub fn says(m: &Message) -> bool {
    m.role == "user" && !matches!(m.written_by.as_deref(), Some(ANSWERS | RESULTS | QUESTIONS | REPLY))
}

/// The answer before ended with "Shall I fix these?" or the like.
fn offered(before: &[Message]) -> bool {
    before.last().filter(|m| m.role == "assistant").is_some_and(|m| wishes::offers(m.body.split(REPORT).next().unwrap_or("")))
}

// A request to continue inherits the last task, including its read-only limit.
pub fn continuation(words: &str) -> bool {
    static AGAIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)^(?:please[ ,]+)?(?:continue|go on|keep going|resume|retry|try again|pick up|poursuis|continuez|reprends|réessaie)(?: (?:the |my |this |your )?(?:last |previous |interrupted )?(?:task|work|request|la tâche|le travail))?(?: (?:from )?where (?:you|we) (?:left off|stopped))?(?:,? please)?[.!?…]*$"
    ).unwrap());
    AGAIN.is_match(words.trim())
}

/// Begins the list of what was read, under each answer of a review.
const REPORT: &str = "\n\n---\n\n**Read-only review · tool activity**\n\n";

// An allowlist, including when a model asks for a tool it was never offered.
// No commands (even tests can write), delayed kits, delegation or skill programs.
pub fn allowed(name: &str) -> bool {
    matches!(name, "list_files" | "find_text" | "read_file" | "read_project_file" | "show_project_file" |
        crate::threads::SEARCH | "list_repositories" | "list_github" | "read_github" | "use_skill")
}

pub fn read(s: &Step) -> bool {
    matches!(s.tool.as_str(), "read_file" | "read_project_file" | "show_project_file") && s.state == StepState::Done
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
            "read_file" | "read_project_file" | "show_project_file" => {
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
    let mut out = format!("{REPORT}{gap} No project tests run.\n");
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
}
