//! A skill that starts by itself. The model reads one line about each and asks for the one that fits, and the answer
//! shows which it was.

use super::command::{files_for, words_for};
use super::read::command;
use super::tongue::{put, Here, USE};
use super::{check, fits};
use crate::agent::word;
use crate::models::{Model, Place};
use crate::problem::Result;
use crate::store::{Message, Skill, Store};
use crate::tools::{At, Deed, Outcome, Tool, ToolSpec, Tools};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::Arc;

/// How many a model gets to choose from. Small ones choose badly from a long list, and pay for every line of it.
const LOCAL: usize = 8;
const CLOUD: usize = 40;
/// The letters of one line about a skill.
const LINE: usize = 160;
/// A skill this short that names another one only leads there.
const POINTER: usize = 600;

/// When to use one. Try any change on a real small model, on plain questions too: it must not take a skill for "hi".
const ABOUT: &str = "Gives you a skill: instructions for one kind of task. When what the person asks for is clearly one of these, call it first, then do as it says. Most questions need none.";

pub struct UseSkill {
    store: Arc<Store>,
    model: Model,
    /// Those it may start, and those it may only read more of, because the person started them.
    skills: Vec<Skill>,
    started: Vec<Skill>,
    /// The names of the tools in this chat, and of all skills that are on.
    tools: Vec<&'static str>,
    names: Vec<String>,
}

fn line(s: &Skill) -> String {
    let when = if s.when.is_empty() { &s.about } else { &s.when };
    let mut out: String = when.chars().take(LINE).collect();
    if when.chars().count() > LINE {
        // to the last whole word
        out.truncate(out.rfind(' ').unwrap_or(out.len()));
        out.push('…');
    }
    format!("\n- {}: {out}", s.name)
}

/// The skills that were left out of this answer or one before it, after the question that named them last.
pub fn left_out(history: &[Message], answer: &Message, name: &str, from: usize) -> bool {
    answer.without.iter().any(|n| n == name) || history[from..].iter().any(|m| m.without.iter().any(|n| n == name))
}

/// It has files that this model may need to read.
fn reads(s: &Skill, model: &Model) -> bool {
    files_for(s, &words_for(s, model)).iter().any(|f| !check::is_program(f))
}

/// Nothing when no skill fits this chat.
pub fn offered(store: &Arc<Store>, answer: &Message, model: &Model, tools: &Tools, history: &[Message]) -> Result<Tools> {
    let all: Vec<Skill> = store.skills()?.into_iter().filter(|s| s.on && !(s.stays && model.place == Place::Cloud)).collect();
    let mut names: Vec<&'static str> = tools.iter().flat_map(|t| t.available_names()).collect();
    names.push(USE);
    names.sort_unstable();
    names.dedup();
    let (folder, runs) = (names.contains(&"read_file"), names.contains(&"run"));
    let by_person = |s: &Skill| history.iter().rposition(|m| m.skill.as_ref().is_some_and(|u| u.name == s.name)).filter(|n| !left_out(history, answer, &s.name, *n));
    let (started, mut skills): (Vec<Skill>, Vec<Skill>) = all.iter().cloned().partition(|s| by_person(s).is_some());
    let started: Vec<Skill> = started.into_iter().filter(|s| reads(s, model)).collect();
    skills.retain(|s| s.alone && fits(s.needs, folder, runs) && !answer.without.contains(&s.name));
    // those of the person's own making, and those used last, before the rest
    skills.sort_by_key(|s| (std::cmp::Reverse(s.used_at), std::cmp::Reverse(s.created_at)));
    skills.truncate(if model.place == Place::Local { LOCAL } else { CLOUD });
    // the same order every time, or the model app would read everything again
    skills.sort_by(|a, b| a.name.cmp(&b.name));
    if skills.is_empty() && started.is_empty() {
        return Ok(vec![]);
    }
    Ok(vec![Arc::new(UseSkill { store: store.clone(), model: model.clone(), skills, started, tools: names, names: all.into_iter().map(|s| s.name).collect() })])
}

impl UseSkill {
    fn find(&self, name: &str) -> Option<&Skill> {
        let name = command(name.rsplit(':').next().unwrap_or(name));
        self.skills.iter().chain(&self.started).find(|s| s.name == name)
    }

    /// The words of a skill, and of the one it leads to when it does nothing else.
    fn words(&self, s: &Skill) -> String {
        let here = Here { tools: &self.tools, skills: &self.names };
        let whole = |s: &Skill| {
            let words = words_for(s, &self.model);
            put(&s.name, &words, &files_for(s, &words), None, &here)
        };
        let words = whole(s);
        if words.chars().count() > POINTER {
            return words;
        }
        let to = self.names.iter().filter(|n| **n != s.name && [format!("\"{n}\""), format!("`{n}`"), format!("`/{n}`"), format!("/{n} ")].iter().any(|w| words.contains(w.as_str())));
        let next = to.filter_map(|n| self.store.skill_named(n).ok().flatten()).find(|o| o.on && !(o.stays && self.model.place == Place::Cloud));
        next.map_or(words.clone(), |o| format!("{words}\n\nThis is \"{}\":\n{}", o.name, whole(&o)))
    }

    fn file(&self, s: &Skill, name: &str, shown: Value) -> Outcome {
        let bare = |n: &str| n.trim_start_matches("./").trim_start_matches(&format!(".skills/{}/", s.name)).to_lowercase();
        let wanted = bare(name);
        let found = s.files.iter().find(|f| f.to_lowercase() == wanted).or_else(|| s.files.iter().find(|f| f.to_lowercase().ends_with(&format!("/{wanted}"))));
        let Some(file) = found else {
            let texts: Vec<&str> = s.files.iter().map(String::as_str).take(40).collect();
            return Outcome::failed(format!("This skill has no file \"{name}\". It has: {}.", if texts.is_empty() { "none".into() } else { texts.join(", ") }), shown);
        };
        let shown = json!({ "skill": s.name, "file": file });
        match self.store.skill_file(&s.id, file).map(String::from_utf8) {
            Ok(Ok(text)) => Outcome::done(put(&s.name, &text, &[], None, &Here { tools: &self.tools, skills: &self.names }), shown),
            _ => Outcome::failed("This file holds no words.", shown),
        }
    }
}

/// One part of a text that is longer than what the model can take in.
fn part(text: String, room: usize, n: usize) -> String {
    let all = text.chars().count();
    if all <= room {
        return text;
    }
    let parts = all.div_ceil(room);
    let n = n.clamp(1, parts);
    let piece: String = text.chars().skip((n - 1) * room).take(room).collect();
    let more = if n < parts { format!("Call {USE} again with part {} for what comes next.", n + 1) } else { "This is the last part.".into() };
    format!("[Part {n} of {parts}. {more}]\n{piece}")
}

#[async_trait]
impl Tool for UseSkill {
    fn spec(&self) -> ToolSpec {
        let lines: String = self.skills.iter().map(line).collect();
        let names: Vec<&str> = self.skills.iter().chain(&self.started).map(|s| s.name.as_str()).collect();
        let mut inputs = json!({ "skill": { "type": "string", "enum": names } });
        if self.skills.iter().chain(&self.started).any(|s| reads(s, &self.model)) {
            inputs["file"] = json!({ "type": "string", "description": "Only to read one of its other files, by name" });
        }
        let long = self.model.memory.map_or(60_000, |m| m as usize / 4 * 3).min(60_000);
        if self.skills.iter().chain(&self.started).any(|s| words_for(s, &self.model).chars().count() > long) {
            inputs["part"] = json!({ "type": "integer", "description": "Only when told so" });
        }
        let about = if self.skills.is_empty() { "Reads a file of the skill the person chose.".into() } else { format!("{ABOUT}{lines}") };
        ToolSpec { name: USE, about, inputs: json!({ "type": "object", "properties": inputs, "required": ["skill"] }) }
    }

    fn alongside(&self) -> bool {
        true
    }

    fn can_go(&self) -> bool {
        self.started.is_empty()
    }

    fn deed(&self) -> Deed {
        Deed::Looked
    }

    fn starting(&self, inputs: &Value) -> Value {
        json!({ "skill": self.find(word(inputs, "skill")).map_or(word(inputs, "skill"), |s| &s.name), "file": word(inputs, "file") })
    }

    async fn run(&self, inputs: Value, at: &At<'_>) -> Outcome {
        let shown = self.starting(&inputs);
        let Some(s) = self.find(word(&inputs, "skill")) else {
            let names: Vec<&str> = self.skills.iter().chain(&self.started).map(|s| s.name.as_str()).collect();
            return Outcome::failed(format!("There is no such skill. There are: {}. Go on without one if none of them fits.", names.join(", ")), shown);
        };
        let n = inputs["part"].as_u64().unwrap_or(1) as usize;
        let file = word(&inputs, "file");
        if !file.is_empty() && !file.eq_ignore_ascii_case("SKILL.md") {
            let mut out = self.file(s, file, shown);
            out.said = part(out.said, at.room, n);
            return out;
        }
        if self.started.iter().any(|o| o.id == s.id) {
            return Outcome::failed("You have these instructions already: they stand with the person's question. Follow them now.", shown);
        }
        let _ = self.store.skill_was_used(&s.id);
        Outcome::done(format!("Answer what the person asked by these instructions. Where they speak of Claude, an agent or the user, that is you and the person.\n\n{}", part(self.words(s), at.room, n)), shown)
    }
}
