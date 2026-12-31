//! What models are told about threads. Try any change to these words on a real small model as well.

use super::find::Passage;
use super::stays_here;
use crate::chat::{cut, looks_secret};
use crate::problem::Result;
use crate::store::{Chat, Message, Note, State, Store, QUESTIONS, RESULTS};
use crate::web;
use regex::Regex;
use std::sync::LazyLock;

/// For a thread that was given a job.
const JOB: &str = "This chat is a thread: it does one job of a larger piece of work in the project. The job was written by another chat of the project, and your last answer goes back there as the result, so it must hold everything on its own, in about one page unless the job needs more. When something is left open, choose what fits best and say in one line what you chose. Do only this job. Other threads do the other parts.";

/// The same for a conversation that was there before, and that another one asks for something.
const ASKED: &str = "Another conversation of this project asks this one for the following. Answer it right here in plain words, as short as it can be, and make a file or a web page only when that is asked for. Your last answer goes back there as the result, and nobody there reads the rest of this chat, so it must make sense on its own. Go by what was said here before. When something is left open, choose what fits best and say in one line what you chose. Do only this.";

const TOGETHER: &str = "Now answer what I asked for before, with these results brought together. Don't repeat all of it, because I can open each thread: give me the whole picture, the decisions that matter, and where the parts don't fit each other. End with what you suggest to do next.";

/// The same for a thread that shared out the job it was given itself.
const ON: &str = "Now finish the job this thread was given, with these results brought together. Only this answer goes back to the chat that gave you the job, and nobody there reads your threads, so it must hold everything that matters from them, in about one page unless the job needs more. Where the parts don't fit each other, choose what fits best and say so in one line.";

/// For the chat that gave the jobs, below what its threads ask.
const DECIDE: &str = "Answer them now. They get your answer word for word, so write only what they asked for: the fact or the choice, in one or two sentences for each, that make sense on their own. Go by what the person said here and in this project. When only the person can know it and it matters, ask them first with ask_person. Otherwise choose what fits best.";

/// For the thread that asked, below the decision, or in its place. Its job stands behind it once more, because small
/// models lose sight of it.
const DECIDED: &str = "Now do your job with this, all of it in this answer:";
const OPEN: &str = "Nobody could answer your question. Choose what fits best yourself and say in one line what you chose.";

const NOT_ONLINE: &str = "(This was written by a model on the person's PC, and you run online, so you may not read it.)";

/// What the first conversation of a project was called until 1.43, and is still called in projects from then. That says
/// nothing about what is in it.
pub const MAIN: &str = "Main chat";

/// How much of a result stays in the conversation once it was dealt with, in letters.
pub const OLDER: usize = 1000;
/// How much of a job is said again after a decision.
const AGAIN: usize = 2000;

/// The threads a model is told of, newest last. More would cost every question too much.
pub const LISTED: usize = 30;
/// Of these it hears what was asked there since, and so many notes go along with a question.
const NEWS: usize = 5;
const NOTES: usize = 6;

static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?ms)^(```|~~~)([^\n]*)\n(.*?)^(?:```|~~~)[ \t]*$").unwrap());
static MARK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\[【](\d{1,3}(?:\s*,\s*\d{1,3})*)[\]】]").unwrap());

/// The last answer of a chat, for another chat: the numbers of its sources mean nothing there, so they become
/// links. When it is too long, the files in it go first.
pub fn result(chat: &[Message], letters: usize) -> String {
    let mut known = vec![];
    for m in chat {
        web::under(&m.steps, &m.body, &mut known);
    }
    let body = chat.last().map(|m| m.body.trim()).unwrap_or_default();
    let linked = MARK.replace_all(body, |c: &regex::Captures| {
        let found: Option<Vec<String>> = c[1].split(',').map(|n| known.iter().find(|s| s.n.to_string() == n.trim()).map(|s| format!("([{}]({}))", s.title, s.url))).collect();
        found.map_or_else(|| c[0].to_string(), |f| f.join(" "))
    });
    if linked.chars().count() <= letters {
        return linked.into();
    }
    let folded = CODE.replace_all(&linked, |c: &regex::Captures| match c[3].lines().count() {
        0..=8 => c[0].to_string(),
        n => format!("[{} of {n} lines, to be seen in the thread]", if c[2].trim().is_empty() { "a file" } else { c[2].trim() }),
    });
    cut(&folded, letters)
}

/// The endings a language goes by, the ones that are written most first.
const ENDINGS: [(&str, &[&str]); 10] = [
    ("html", &["html", "htm"]), ("markdown", &["md", "markdown"]), ("mermaid", &["mmd", "mermaid"]), ("python", &["py"]), ("javascript", &["js", "mjs"]),
    ("typescript", &["ts"]), ("rust", &["rs"]), ("csharp", &["cs"]), ("bash", &["sh"]), ("powershell", &["ps1"]),
];

/// Every finished block of code in an answer, with what stands behind its first mark. The same rules as `findPieces`
/// in `src/panel/find.ts`: small models put blocks inside of a document without longer marks around it.
fn blocks(answer: &str) -> Vec<(String, String)> {
    let mark = |line: &str| {
        let line = line.trim();
        let c = line.chars().next().filter(|c| ['`', '~'].contains(c))?;
        let n = line.chars().take_while(|x| *x == c).count();
        let info = line[n..].trim();
        (n >= 3 && !info.contains('`')).then(|| (c, n, info.to_lowercase()))
    };
    let lines: Vec<&str> = answer.lines().collect();
    let (mut out, mut at) = (vec![], 0);
    while at < lines.len() {
        let Some((c, n, info)) = mark(lines[at]) else {
            at += 1;
            continue;
        };
        let nests = ["md", "markdown"].contains(&info.split(' ').next().unwrap_or_default());
        let mut inner = false;
        let end = (at + 1..lines.len()).find(|l| match mark(lines[*l]) {
            Some((x, m, _)) if x != c || m < n => false,
            Some((.., more)) if !more.is_empty() => { inner = nests; false }
            Some(_) if inner => { inner = false; false }
            Some(_) => true,
            None => false,
        });
        let Some(end) = end else { break };
        out.push((info, lines[at + 1..end].join("\n")));
        at = end + 1;
    }
    out
}

/// The words of the file called `name` in an answer, without what stands around it. The last one with the same
/// ending, unless one has exactly this name. None when there is no such file, or only a change to one.
pub fn file_in(answer: &str, name: &str) -> Option<String> {
    let ending = name.rsplit_once('.')?.1.trim().to_lowercase();
    let mut all = blocks(answer);
    all.retain(|(_, words)| !words.contains("<<<<<<< ") && !crate::eyes::has_edit(words));
    let is = |info: &str| {
        let language = info.split([' ', ':']).next().unwrap_or_default();
        language == ending || ENDINGS.iter().any(|(l, ends)| (*l == language || ends.contains(&language)) && ends.contains(&ending.as_str()))
    };
    let named = all.iter().rfind(|(info, _)| info.split([' ', ':', '"', '=']).any(|w| w == name.trim().to_lowercase()));
    named.or_else(|| all.iter().rfind(|(info, _)| is(info))).map(|(_, words)| words.clone())
}

/// What comes before a job. Small models write a job as a story now and then, and not as something to do, so the
/// thread also hears it from the person. Or they give every thread the whole of it, so it also hears its name. `own`
/// when the chat is a thread, and not one that was there before. `trial/src/sim/script.rs` knows how this ends.
pub fn job(name: &str, said: &[String], own: bool) -> String {
    let said: String = said.iter().map(|s| format!("<said>\n{s}\n</said>\n")).collect();
    let said = if said.is_empty() { said } else { format!("[What the person said before, so that you know what your job is a part of:]\n{said}\n") };
    let (about, yours) = if own { (JOB, "Your part of it is") } else { (ASKED, "This is for") };
    format!("[{about}]\n\n{said}{yours} \"{name}\", and only this one:\n")
}

/// The day something was said, where the person is.
pub fn day(ms: i64) -> String {
    let at = time::OffsetDateTime::from_unix_timestamp(ms / 1000).unwrap_or(time::OffsetDateTime::UNIX_EPOCH);
    let here = time::UtcOffset::current_local_offset().unwrap_or(time::UtcOffset::UTC);
    at.to_offset(here).date().to_string()
}

/// What was said elsewhere, a line for each.
pub fn passages(all: &[Passage]) -> String {
    let line = |p: &Passage| {
        let who = match &p.said.asked {
            None if p.said.by_person => "the person".into(),
            Some(asked) if !asked.trim().is_empty() && !looks_secret(asked) => format!("an answer to \"{}\"", cut_short(asked)),
            _ => "an answer".to_string(),
        };
        // An automatic title can repeat the whole original, including a superseded choice.
        let title = if p.at.start > 0 || p.at.end < p.said.body.len() { "Project conversation" } else { &p.said.title };
        format!("- \"{title}\", {}, {who}: \"{}\"", day(p.said.at), p.words())
    };
    all.iter().map(line).collect::<Vec<_>>().join("\n")
}

/// The first words of a question, to know it by.
fn cut_short(question: &str) -> String {
    let line = question.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= 100 { line } else { line.chars().take(99).collect::<String>() + "…" }
}

/// What comes before a question by itself, see find.rs. `trial/src/sim/script.rs` knows how this begins.
pub fn found(all: &[Passage]) -> String {
    if all.is_empty() {
        return String::new();
    }
    format!("[Found in other conversations of this project, for the question below. Newest first. Prefer later corrections by the person. If several games fit, ask which one. Use what fits, and say nothing about it when it does not fit.\n{}]\n\n", passages(all))
}

fn open(asked: &str) -> String {
    format!("[Threads you started need a decision before they can go on:]\n{asked}\n\n{DECIDE}")
}

/// A question of a thread or the decision about it, for the model that has to deal with it.
pub fn between(store: &Store, m: &Message, cloud: bool) -> String {
    // one that is gone may have been from a model on this PC as well
    let stays = cloud && m.brings.iter().filter_map(|b| b.answer.as_ref()).any(|id| store.message(id).map_or(true, |a| stays_here(&a, cloud)));
    let words = if stays { NOT_ONLINE } else { m.body.trim() };
    if m.written_by.as_deref() == Some(QUESTIONS) {
        return open(words);
    }
    // what it was at when it asked
    let task = m.parent_id.as_ref().and_then(|a| store.task_of(a).ok().flatten());
    let next = match task.as_ref().map(|q| (q.written_by.as_deref(), q.body.trim())) {
        Some((Some(QUESTIONS), asked)) => open(asked),
        Some((Some(RESULTS), _)) => ON.into(),
        other => format!("{DECIDED}\n{}", cut(other.map_or("", |(_, job)| job), AGAIN)),
    };
    if words.is_empty() { format!("{OPEN}\n\n{next}") } else { format!("[The answer from the chat that gave you this job:]\n{words}\n\n{next}") }
}

/// A decision, for the threads beside the one that asked.
pub fn decided(asked: &str, answer: &str) -> String {
    let line = |t: &str, letters: usize| t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(letters).collect::<String>();
    format!("Another thread asked: {} The decision: {}", line(asked, 300), line(answer, 500))
}

/// What other chats told this one, a line for each. Only the last ones count.
fn notes(all: &[Note], cloud: bool) -> Option<String> {
    let may: Vec<&Note> = all.iter().filter(|n| !(cloud && n.local)).collect();
    let line = |n: &&Note| format!("- \"{}\", {}: {}", n.title, day(n.created_at), n.words);
    let lines: Vec<String> = may[may.len().saturating_sub(NOTES)..].iter().map(line).collect();
    Some(lines.join("\n")).filter(|l| !l.is_empty())
}

/// The same before a question. `trial/src/sim/script.rs` knows how this begins.
pub fn heard(all: &[Note], cloud: bool) -> String {
    notes(all, cloud).map_or(String::new(), |lines| format!("[Another conversation of this project told this one, newest last. This is so now, whatever was said here before:\n{lines}]\n\n"))
}

/// The same while an answer is being written. `end` when the model thinks it is done.
pub fn meanwhile(all: &[Note], cloud: bool, end: bool) -> Option<String> {
    let then = if end { "When that changes what you did, change it now, and write the parts of your answer that are different. When it changes nothing, say so in one short sentence." } else { "Go on with this in mind." };
    notes(all, cloud).map(|lines| format!("While you worked, another conversation of this project told you:\n{lines}\n\n{then}"))
}

/// How far the threads of this chat are, and what the person asked in them since the last answer here. The names of the
/// other conversations are not told: that would change with each of them, and a local model would read the question
/// before this one again. `trial/src/sim/script.rs` knows how this begins.
pub fn list(store: &Store, chat: &Chat, cloud: bool, since: Option<i64>) -> Result<String> {
    let own: Vec<String> = store.given(&chat.id, false)?.into_iter().map(|c| c.id).collect();
    if own.is_empty() {
        return Ok(String::new());
    }
    let mut all = store.conversations(chat.project_id.as_deref().unwrap_or_default(), &chat.id, cloud)?;
    all.retain(|c| own.contains(&c.id));
    if all.is_empty() {
        return Ok(String::new());
    }
    let mut news = std::collections::HashMap::new();
    let mut changed: Vec<&Chat> = all.iter().filter(|c| since.is_some_and(|s| c.updated_at > s)).collect();
    changed.sort_by_key(|c| std::cmp::Reverse(c.updated_at));
    for c in changed.into_iter().take(NEWS) {
        let asked = store.last_asked(&c.id, since.unwrap_or_default())?.filter(|q| !looks_secret(q));
        news.extend(asked.map(|q| (c.id.clone(), format!(", new there: \"{}\"", cut_short(&q)))));
    }
    let lines: Vec<String> = all[all.len().saturating_sub(LISTED)..]
        .iter()
        .map(|c| {
            let now = match c.last {
                _ if c.asks => "waits for a decision",
                _ if c.waits => "working",
                Some(State::Waiting | State::Running) => "working",
                Some(State::Done) => "done",
                _ => "not finished",
            };
            format!("\"{}\" ({now}{})", c.title, news.get(&c.id).map_or("", |n| n))
        })
        .collect();
    Ok(format!("[The threads you started now: {}]\n\n", lines.join(", ")))
}

/// The results that come with a question. `room` is for all of them together, in letters, and `job` is set when
/// they are for a job the chat was given itself.
pub fn brought(store: &Store, m: &Message, cloud: bool, room: usize, job: bool) -> Result<String> {
    let done = m.brings.iter().filter(|b| b.answer.is_some()).count().max(1);
    let mut out = String::from("[What the threads you started came back with:]\n\n");
    for b in &m.brings {
        // another one may have taken its place, and there is none when the thread was deleted since
        let answer = b.answer.as_ref().and_then(|id| store.message(id).ok().or_else(|| store.last_done(&b.thread).ok()?));
        let said = match answer {
            None if b.answer.is_some() => "(This thread was deleted.)".into(),
            None => "(This one did not finish. The person can go on with it.)".into(),
            Some(a) if stays_here(&a, cloud) => NOT_ONLINE.into(),
            Some(a) => {
                let mut chat = store.history(&a.id, cloud)?;
                chat.push(a);
                result(&chat, (room / done).max(600))
            }
        };
        out.push_str(&format!("<thread name=\"{}\">\n{said}\n</thread>\n\n", b.name));
    }
    if m.body.trim().is_empty() {
        out.push_str(if job { ON } else { TOGETHER });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_taken_out_of_an_answer() {
        let answer = "Here:\n```html Clock\n<p>now</p>\n```\nand\n```python tick.py\nprint(1)\n```\n```py\nprint(2)\n```\nHave fun.";
        assert_eq!(file_in(answer, "clock.html").as_deref(), Some("<p>now</p>"));
        assert_eq!(file_in(answer, "tick.py").as_deref(), Some("print(1)"), "the one with this name");
        assert_eq!(file_in(answer, "other.PY").as_deref(), Some("print(2)"), "or the last one of its kind");
        for whole in ["Clock", "notes.md", "a.rs", ""] {
            assert_eq!(file_in(answer, whole), None, "{whole}");
        }
        // a document keeps the code that is in it
        let plan = "```markdown Plan\n# Plan\n```js\nlet a\n```\nThe end.\n```\nDone.";
        assert_eq!(file_in(plan, "plan.md").as_deref(), Some("# Plan\n```js\nlet a\n```\nThe end."));
        // a change is no file, and neither is one that was not finished
        assert_eq!(file_in("```html\n<<<<<<< SEARCH\na\n=======\nb\n>>>>>>> REPLACE\n```", "a.html"), None);
        assert_eq!(file_in("```html\n<p>", "a.html"), None);
    }
}
