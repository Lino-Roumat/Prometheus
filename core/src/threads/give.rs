//! Sharing work out. The model writes the list, and the person starts it, unless they chose not to be asked.

use super::asks::{Asks, Deed};
use super::by_name;
use crate::cards;
use crate::chat::{cut, review, Answers};
use crate::events::Event;
use crate::models::{Model, Place};
use crate::problem::{Problem, Result};
use crate::store::{Chat, Message, NewAnswer, NewChat, NewQuestion, StepState, ANSWERS, JOB, QUESTIONS, REPLY, RESULTS};
use crate::tools::{At, Outcome, Tool, ToolSpec};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// The list a person sees is never longer than this. The rest can follow, because a small model that is told no
/// says that it started them all the same.
const MOST: usize = 8;
const NAME: usize = 60;
/// What the tool is called.
const NAME_OF: &str = "start_threads";
/// How many of the person's last questions go along with a job, and how much of each, in letters.
const SAID: usize = 3;
const LONG: usize = 2000;
/// The jobs a chat may give without a question since the person last wrote there. Results come back by themselves and
/// can lead to more work, so without this it could go on for ever.
const ALONE: usize = 24;

/// For a conversation the person started.
const OWN: &str = "The work of this chat you do yourself, right here, also when it has a few parts, such as a plan, an outline or a scene. But when the person wants several long texts, such as the chapters of a guide or a book, don't write those here: call start_threads right away with one thread for each text, all in one call. The same when the person asks for threads or agents.";
const OWN_ASKS: &str = " They see that list and decide, and if they say no, you do all of it here.";

/// For a thread, and for any chat while it is on a job. That was already cut to size, and while it waits for a yes, everyone waits.
const GIVEN: &str = "Do all of the job of this chat yourself, right here, also when it has several parts. The threads the person asked for before are at work already, and this chat is one of them. Call start_threads only when the job itself says in so many words to use threads or agents, or the person does so after it: then one thread for each part, all in one call.";
const GIVEN_ASKS: &str = " The person sees that list and decides, and if they say no, you do all of it here.";

/// Small models would rather guess than ask, and a guess costs the work of every thread.
const UNKNOWN: &str = " This project is new and says nothing yet about what it is. When the person wants work on something of theirs and doesn't say what it is about, start nothing and write no draft: ask them first, with ask_person.";

/// Whether a question has this title in it. One word alone, such as "Music", means the conversation only in quotes.
fn calls(question: &str, title: &str) -> bool {
    let (question, title) = (question.to_lowercase(), title.trim().to_lowercase());
    let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    let one = !title.contains(char::is_whitespace);
    !title.is_empty() && question.match_indices(&title).any(|(at, _)| {
        let (before, after) = (question[..at].chars().next_back(), question[at + title.len()..].chars().next());
        if one { before.is_some_and(|c| "\"'“„«‘".contains(c)) && !word(after) } else { !word(before) && !word(after) }
    })
}

pub struct Give {
    pub all: Answers,
    /// The chat that gives the work.
    pub chat: Chat,
    pub model: Model,
    pub effort: String,
    /// Another chat waits for this answer.
    pub on_job: bool,
}

#[derive(Deserialize)]
struct Job {
    #[serde(default, alias = "title")]
    name: String,
    #[serde(default, alias = "task", alias = "work")]
    job: String,
}

/// One line of the list, as the screen shows it.
#[derive(Serialize)]
struct Line {
    name: String,
    job: String,
    /// The thread that does it: known before the start when it goes on in one that is there.
    chat: Option<String>,
}

/// What the person said and attached here, which every thread gets along with its job.
#[derive(Default)]
struct Said {
    words: Vec<String>,
    files: Vec<String>,
}

/// Small models write the list as text now and then, or a single thread without a list.
fn jobs(inputs: &Value) -> Vec<Job> {
    let list = &inputs["threads"];
    let read = list.as_str().and_then(|t| serde_json::from_str::<Value>(t).ok());
    let list = read.as_ref().unwrap_or(list);
    let one = |v: &Value| serde_json::from_value::<Job>(v.clone()).ok();
    let all = match list {
        Value::Array(all) => all.iter().filter_map(one).collect(),
        Value::Object(_) => one(list).into_iter().collect(),
        _ => one(inputs).into_iter().collect::<Vec<_>>(),
    };
    all.into_iter().filter(|j| !j.name.trim().is_empty() && !j.job.trim().is_empty()).collect()
}

/// Small models write names like those of files now and then: Act_1_The_Storm.
fn short(name: &str) -> String {
    let name = if name.trim().contains(' ') { name.into() } else { name.replace('_', " ") };
    name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(NAME).collect()
}

fn names<'a>(all: impl IntoIterator<Item = &'a Line>) -> String {
    all.into_iter().map(|l| format!("\"{}\"", l.name)).collect::<Vec<_>>().join(", ")
}

impl Give {
    /// Neither the project nor any chat in it says what the work is about.
    fn knows_nothing(&self) -> Result<bool> {
        let p = self.all.store.project(self.chat.project_id.as_deref().unwrap_or_default())?;
        let said = !p.about.is_empty() || !p.instructions.is_empty() || !p.files.is_empty() || p.folder.is_some() || p.repo.is_some();
        // the question and the answer to it that is being written
        Ok(!said && self.all.store.messages(&self.chat.id)?.len() <= 2 && self.others()?.is_empty())
    }

    /// Nothing asks before a thread begins, so the model isn't told that it does.
    fn free(&self) -> bool {
        self.all.store.asks().is_ok_and(|a| a == Asks::Never)
    }

    fn others(&self) -> Result<Vec<Chat>> {
        self.all.store.conversations(self.chat.project_id.as_deref().unwrap_or_default(), &self.chat.id, self.model.place == Place::Cloud)
    }

    /// The conversations that may get something to do, and those that wait for this one: two that wait for each other
    /// would do so for ever. While this chat is on a job it goes on with its own threads only.
    fn there(&self) -> Result<(Vec<Chat>, Vec<Chat>)> {
        let store = &self.all.store;
        let own: Vec<String> = store.given(&self.chat.id, false)?.into_iter().map(|c| c.id).collect();
        let (mut may, mut waiting) = (vec![], vec![]);
        for c in self.others()? {
            if store.below(&c.id)?.contains(&self.chat.id) {
                waiting.push(c);
            } else if !self.on_job || own.contains(&c.id) {
                may.push(c);
            }
        }
        Ok((may, waiting))
    }

    /// The list, and the names in it that this chat can't give anything to.
    fn lines(&self, inputs: &Value) -> Result<(Vec<Line>, Vec<String>)> {
        let (all, waiting) = self.there()?;
        let mut out: Vec<Line> = vec![];
        let mut never = vec![];
        for j in jobs(inputs) {
            let name = short(&j.name);
            // the same name twice in one list would be one thread with two jobs at once
            if out.iter().any(|l| l.name.to_lowercase() == name.to_lowercase()) {
                continue;
            }
            if waiting.iter().any(|c| c.title.to_lowercase() == name.to_lowercase()) {
                never.push(name);
                continue;
            }
            let there = by_name(all.clone(), &name).filter(|c| c.title.to_lowercase() == name.to_lowercase());
            out.push(Line { name, job: j.job.trim().into(), chat: there.map(|c| c.id) });
        }
        Ok((out, never))
    }

    /// A thread with a job passes on what came with that.
    fn said(&self, answer: &str) -> Result<Said> {
        let mut out = Said::default();
        let before = self.all.store.history(answer, self.model.place == Place::Cloud)?;
        let own: Vec<_> = before.iter().filter(|m| m.role == "user" && ![Some(RESULTS), Some(ANSWERS), Some(QUESTIONS), Some(REPLY)].contains(&m.written_by.as_deref())).collect();
        for m in &own[own.len().saturating_sub(SAID)..] {
            if m.written_by.as_deref() == Some(JOB) {
                out.words.extend(m.said.iter().cloned());
            } else {
                out.words.extend(Some(cut(&m.body, LONG)).filter(|w| !w.is_empty()));
            }
            for f in &m.files {
                if !out.files.contains(&f.id) {
                    out.files.push(f.id.clone());
                }
            }
        }
        out.words.drain(..out.words.len().saturating_sub(SAID));
        // what they answered to questions, also in the answer that is being written. A model online gets none that a
        // model on this PC asked.
        let stays = |m: &Message| self.model.place == Place::Cloud && m.place == Some(Place::Local);
        let asked: Vec<String> = before.iter().filter(|m| !stays(m)).flat_map(|m| cards::said(&m.steps)).chain(cards::said(&self.all.store.message(answer)?.steps)).collect();
        out.words.extend(asked[asked.len().saturating_sub(SAID)..].iter().cloned());
        Ok(out)
    }

    /// Begins one job, in a new thread or in one that is there. Returns the thread.
    fn begin(&self, line: &Line, said: &Said, web: bool) -> Result<String> {
        let store = &self.all.store;
        let new = NewAnswer { model: &self.model, effort: &self.effort, web };
        let question = NewQuestion { body: &line.job, files: &said.files, written_by: Some(JOB), said: &said.words, ..NewQuestion::default() };
        let (chat, answer) = match &line.chat {
            Some(chat) => (chat.clone(), store.ask(chat, &question, &new)?),
            None => store.start_chat(&NewChat { title: &line.name, named: true, project: self.chat.project_id.as_deref() }, &question, &new)?,
        };
        store.add_job(&self.chat.id, &chat, &answer)?;
        (self.all.tell)(Event::Chat { chat: store.chat(&chat)? });
        self.all.begin(chat.clone(), answer, self.model.clone(), self.effort.clone());
        (self.all.tell)(Event::Begun { chat_id: chat.clone() });
        Ok(chat)
    }

    /// More is to come in the thread that is there for this, so a new one has to do it.
    fn is_busy(&self, line: &Line) -> bool {
        line.chat.as_ref().is_some_and(|c| self.all.store.chat(c).is_ok_and(|c| self.all.unsettled(&c)))
    }

    /// How many jobs were given here since the person last wrote, or since this thread got its own.
    fn alone(&self, answer: &str) -> Result<usize> {
        let before = self.all.store.history(answer, self.model.place == Place::Cloud)?;
        let since = before.iter().rposition(|m| m.is_from_person() || m.written_by.as_deref() == Some(JOB)).unwrap_or(0);
        let now = self.all.store.message(answer)?;
        let given = before[since..].iter().chain([&now]).flat_map(|m| &m.steps).filter(|s| s.tool == NAME_OF && s.state == StepState::Done);
        Ok(given.map(|s| s.shown["threads"].as_array().map_or(0, Vec::len)).sum())
    }

    /// Whether the person sees the list first. One question is enough for a list with old and new threads in it.
    fn asks(&self, lines: &[Line], answer: &str) -> Result<bool> {
        let new = lines.iter().any(|l| l.chat.is_none() || self.is_busy(l));
        let deed = if new { Deed::Create } else { Deed::Message };
        for l in lines {
            // only the person lets a thread that was to look around change things
            if let Some(there) = &l.chat {
                if review::ends(&self.all.store.messages(there)?, &l.job) {
                    return Ok(true);
                }
            }
        }
        Ok(self.all.store.asks()?.before(deed) || self.alone(answer)? + lines.len() > ALONE)
    }

    /// `asked` when the person saw the list. Without that, a thread that is busy by now can't become a new one where
    /// new ones need a yes.
    fn start(&self, lines: &mut [Line], picked: &[usize], answer: &str, asked: bool) -> Result<()> {
        let _one = self.all.one.lock().unwrap_or_else(|e| e.into_inner());
        if !asked && self.all.store.asks()?.before(Deed::Create) && picked.iter().any(|n| self.is_busy(&lines[*n])) {
            return Err(Problem::new("busy"));
        }
        let web = self.all.store.chat(&self.chat.id)?.web;
        let said = self.said(answer)?;
        self.all.hold_threads(&self.chat.id, answer)?;
        for n in picked {
            // the person may have asked something in it while the list was waiting
            if self.is_busy(&lines[*n]) {
                lines[*n].chat = None;
            }
            lines[*n].chat = Some(self.begin(&lines[*n], &said, web)?);
        }
        Ok(())
    }
}

#[async_trait]
impl Tool for Give {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: NAME_OF,
            about: format!("Shares work out: starts one thread for each job. Threads work by themselves and their results come back to this chat. A thread knows the project's instructions and files and what the person last said here. It can open and change what was made in this chat, by its name, but it sees nothing else of your answers. A conversation of this project that is there already can also be asked for something this way, by its name, and its answer comes back here. {}", if self.free() { "They begin at once." } else { "The person sees the list first and can say no." }),
            inputs: json!({ "type": "object", "properties": { "threads": { "type": "array", "items": { "type": "object", "properties": {
                "name": { "type": "string", "description": "Two to five words. The name of a thread or conversation that is already there gives that one more to do." },
                "job": { "type": "string", "description": "Everything it needs: what to do, what was decided here that matters for it, and what its result must hold and how long it should be. Give the job, don't do it here." }
            }, "required": ["name", "job"] } } }, "required": ["threads"] }),
        }
    }

    fn hint(&self) -> String {
        let own = !self.on_job && self.chat.parent.is_none();
        let (words, asks) = if own { (OWN, OWN_ASKS) } else { (GIVEN, GIVEN_ASKS) };
        let first = if own && self.knows_nothing().unwrap_or(false) { UNKNOWN } else { "" };
        format!("{words}{}{first}", if self.free() { "" } else { asks })
    }

    /// The person calls a conversation by its name, but doesn't say that it is one. A small model takes it for a
    /// thing. `trial/src/sim/script.rs` knows this.
    fn about(&self, question: &str) -> Option<String> {
        let (may, _) = self.there().ok()?;
        let named: Vec<String> = may.iter().rev().filter(|c| calls(question, &c.title)).take(3).map(|c| format!("\"{}\"", c.title)).collect();
        let (first, more) = (named.first()?, named.len() > 1);
        let (are, that) = if more { ("are other conversations", "their names") } else { ("is another conversation", "that name") };
        let all = if more { named.join(", ") } else { first.clone() };
        Some(format!("({all} {are} of this project. Only to have work done or a question answered there, call start_threads with {that}.)"))
    }

    async fn run(&self, inputs: Value, at: &At<'_>) -> Outcome {
        let (mut lines, never) = match self.lines(&inputs) {
            Ok(l) => l,
            Err(p) => return Outcome::failed(format!("This failed inside Prometheus: {}", p.code), Value::Null),
        };
        let never = if never.is_empty() { String::new() } else { format!(" Nothing was given to {}, because it waits for what this chat finds. Your answer goes there by itself.", never.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", ")) };
        if lines.is_empty() && !never.is_empty() {
            return Outcome::failed(never.trim_start(), Value::Null);
        }
        if lines.is_empty() {
            return Outcome::failed("Nothing was started. Give a list of threads, each with a name and a job.", Value::Null);
        }
        let over = lines.split_off(MOST.min(lines.len()));
        let shown = json!({ "threads": lines });
        // when that can't be found out, it asks
        let asked = self.asks(&lines, at.message_id).unwrap_or(true);
        let mut picked: Vec<usize> = (0..lines.len()).collect();
        if asked {
            let mut question = shown.clone();
            question["ask"] = json!({ "what": "threads" });
            question["over"] = json!(over.iter().map(|l| &l.name).collect::<Vec<_>>());
            let reply = at.ask(question).await;
            if !reply.yes {
                return Outcome::refused(&reply, shown);
            }
            picked = reply.picked.unwrap_or(picked);
        }
        picked.retain(|n| *n < lines.len());
        picked.dedup();
        if let Err(p) = self.start(&mut lines, &picked, at.message_id, asked) {
            return Outcome::failed(format!("Not everything could be started ({}). Tell the person.", p.code), json!({ "threads": lines }));
        }
        let (started, left): (Vec<_>, Vec<_>) = lines.into_iter().enumerate().partition(|(n, _)| picked.contains(n));
        let (started, left): (Vec<Line>, Vec<Line>) = (started.into_iter().map(|(_, l)| l).collect(), left.into_iter().map(|(_, l)| l).collect());
        let mut without = if left.is_empty() { String::new() } else { format!(" The person left out {}.", names(&left)) };
        if !over.is_empty() {
            without.push_str(&format!(" Not started, because {MOST} at once is the most: {}. Say that these can follow when the others are back.", names(&over)));
        }
        without.push_str(&never);
        let shown = json!({ "threads": started });
        Outcome::done(
            format!("Started: {}.{without} They have only just begun: nothing is done yet, and their results come to this chat by themselves. Tell the person that in one short sentence, then stop. Don't do their jobs here and don't guess what they will find.", names(&started)),
            shown,
        )
        .later(format!("Started: {}.{without}", names(&started)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_read_however_it_was_written() {
        let two = json!([{ "name": "Act one", "job": "Plan it" }, { "title": " Act two ", "task": "Plan it" }, { "name": "", "job": "x" }]);
        for inputs in [json!({ "threads": two }), json!({ "threads": two.to_string() })] {
            assert_eq!(jobs(&inputs).iter().map(|j| short(&j.name)).collect::<Vec<_>>(), ["Act one", "Act two"]);
        }
        assert_eq!((short("Act_1_The_Storm"), short(" Fix  my_file.txt ")), ("Act 1 The Storm".into(), "Fix my_file.txt".into()));
        assert_eq!(jobs(&json!({ "threads": { "name": "One", "job": "x" } })).len(), 1);
        assert_eq!(jobs(&json!({ "name": "One", "job": "x" })).len(), 1);
        assert!(jobs(&json!({ "threads": "soon" })).is_empty() && jobs(&json!({})).is_empty());
    }

    #[test]
    fn a_question_that_names_a_conversation() {
        for q in ["Give The map this to do", "Let the map draw it.", "ask \"the map\": how big?"] {
            assert!(calls(q, "The map"), "{q}");
        }
        assert!(!calls("Open the maps", "The map") && !calls("Bathe mapless", "The map") && !calls("anything", " "));
        // one word is mostly just that word
        assert!(calls("Ask \"Music\" for drums", "Music") && !calls("Make music for the game", "Music"));
    }
}
