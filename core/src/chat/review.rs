//! Decide once from the person's request. Model output, skill instructions and Max's
//! internal editing passes cannot grant permissions or turn a review into an edit.
use crate::store::{Message, Step, StepState, ANSWERS};
use regex::Regex;
use std::sync::LazyLock;

/// Outside of a project there is nothing to change but what is on GitHub: "Review this film" is a question like any other.
pub fn requested(history: &[Message], project: bool) -> bool {
    history.iter().rev().filter(|m| m.role == "user" && m.written_by.as_deref() != Some(ANSWERS))
        .find(|m| !continuation(&m.body))
        .filter(|m| project || crate::github::intent::requested(&m.body))
        .is_some_and(|m| review(&m.body) || m.skill.as_ref().is_some_and(|s| review(&s.name)))
}

// A request to continue inherits the last task, including its read-only limit.
pub(super) fn continuation(words: &str) -> bool {
    static AGAIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)^(?:please[ ,]+)?(?:continue|go on|keep going|resume|retry|try again|pick up|poursuis|continuez|reprends|réessaie)(?: (?:the |my |this |your )?(?:last |previous |interrupted )?(?:task|work|request|la tâche|le travail))?(?: (?:from )?where (?:you|we) (?:left off|stopped))?(?:,? please)?[.!?…]*$"
    ).unwrap());
    AGAIN.is_match(words.trim())
}

/// Review only when that is all the person asks for. A limit inside a wish, such as "make the jump
/// higher, but don't change the level", is for the model to follow and takes nothing away from it.
fn review(question: &str) -> bool {
    // An example tool call may include a PR title or file content called "Review".
    let words = question.trim_start().strip_prefix("Use:").map_or(question, |args| args.split('{').next().unwrap_or(args));
    let words = &words.replace('’', "'");
    // "Don't change anything", but not "don't change anything else" or "don't change the colours".
    static LIMIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)\b(?:(?:do not|don't|never|without) (?:edit|chang|modify|touch|writ)(?:e|ing)?(?: (?:anything|any (?:of (?:my|the) )?(?:code|files?)|(?:my|the|this) (?:code|files?|project|folder|repo(?:sitory)?)|it))?|no (?:edits|changes)|ne (?:change|modifie|touche) rien|sans rien (?:changer|modifier|toucher))( (?:else|to|in|of|about|for|d'autre|dans|au|à|aux)\b| +[a-z]+)?"
    ).unwrap());
    let mut limited = false;
    let words = LIMIT.replace_all(words, |c: &regex::Captures| {
        limited |= c.get(1).is_none_or(|next| matches!(next.as_str().trim().to_lowercase().as_str(), "and" | "but" | "just" | "only" | "yet" | "please" | "now" | "then" | "et" | "mais"));
        " "
    });
    static WISH: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)(?:^|[.!?;:,\n(]|\b(?:and|then|but|or|also|please|you|to|now|just|et|puis|mais|ou|tu|de|à))\s*(?:make (?:(?:it|this|that|them|my|the|its|every|all|each) )|add|build|create|fix|repair|correct|change|modify|remove|delete|rename|replace|turn|improve|update|rewrite|refactor|implement|apply|slow|speed|raise|lower|move|edit|ajoute|crée|corrige|répare|remplace|supprime|mets|rends|améliore|change|modifie)(?:[rz]|er|ez)?\b"
    ).unwrap());
    if WISH.is_match(&words) {
        return false;
    }
    static LOOK: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?ix)
        # asked for right away, or after 'please' and the like
        (?:^|[.!?;:,\n(]|\b(?:please|you|to|and|then|just|only|now|let's|me|et|puis|tu|de|à|peux-tu|pourrais-tu)\b)\s*
            (?:(?:carefully|quickly|critically)\s+)?
            (?:review|audit|auditer|auditez?|inspect|inspecte[rz]?|examine[rz]?|relis|relire|relisez|revise\ le\ code)\b
        # or as a thing to do
        |\b(?:do|give|run|start|need|want|get|fais|fait|faire|donne)\b[^.!?\n]{0,40}\b(?:review|audit|revue)\b
        |[-/]review\b|\bin\ review\ mode\b|\b(?:code\ review|revue\ de\ code)\b
        |\banaly[sz]e\ (?:this\ |the\ |my\ )?(?:code|files?|folder|changes)\b
        |\b(?:read[\ -]only|lecture\ seule|look\ over|look\ for\ (?:bugs|mistakes))\b
        |\bcheck\ .{0,80}\ for\ (?:bugs|errors|mistakes)\b"
    ).unwrap());
    // A follow-up may refer to a past review while requesting a new edit.
    static PAST: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)\b(?:from|after|based on) (?:the |your |our )(?:last |previous )?(?:review|audit)\b"
    ).unwrap());
    let words = PAST.replace_all(&words, " ");
    limited || LOOK.is_match(&words) || crate::github::intent::audit(&words)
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
        for q in ["In review mode", "Review PR #3", "/requesting-code-review file.py", "Look over shop.py", "Audit", "Analyse ce projet", "En lecture seule", "Don't edit anything",
            "Can you review my code?", "Do a full review of this folder", "requesting-code-review", "Look over shop.py for mistakes. Don't change anything.",
            "What does game.js do? Don’t change it.", "Explain the code, no changes please", "Fais une revue de ce dossier", "Review the code and make a list of mistakes"] {
            assert!(review(q), "{q}");
        }
        for q in ["Preview this page", "Update the repository", "Apply the proposed fix", "Fix the issues from your review",
            "Make the jump higher, but don't change the level", "Slow the enemies down. Don't change anything else.", "Don't change the colours, only the font",
            "Fix the score without changing the code of the levels", "Build a game. The ground must be read-only", "Rends le héros plus rapide, ne change rien d'autre",
            "Review shop.py and fix the mistakes", "Add a page with customer reviews", "Write a review of the film Dune", "What do the reviews say about this phone?",
            "The enemy doesn't move and I don't know why", "Make this one slower, no changes to the others", "Use: open_pull_request {\"title\":\"Review\"}"] {
            assert!(!review(q), "{q}");
        }
    }
}
