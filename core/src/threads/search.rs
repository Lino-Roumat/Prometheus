//! Looking in the other conversations of the project. Nothing of them goes along with a question by itself: what they say
//! about something else led models away, so the person has to ask for it.

use super::{by_name, find, told};
use crate::chat::{cut, Answers};
use crate::problem::Result;
use crate::store::{Chat, Scope, State};
use crate::tools::{At, Deed, Outcome, Tool, ToolSpec};
use async_trait::async_trait;
use serde_json::{json, Value};

pub const SEARCH: &str = "search_conversations";
/// The questions of a conversation that a model is told of, newest last.
const QUESTIONS: usize = 12;

pub struct Search {
    pub all: Answers,
    pub project: String,
    /// The chat that asks.
    pub chat: String,
    pub cloud: bool,
}

impl Search {
    /// The conversations it can read, the first one made first.
    fn others(&self) -> Result<Vec<Chat>> {
        self.all.store.conversations(&self.project, &self.chat, self.cloud)
    }

    /// How far it is, for the model.
    fn stands(&self, c: &Chat) -> &'static str {
        match c.last {
            _ if self.all.unsettled(c) => "It is still working on something, so this may change.",
            Some(State::Done) => "",
            _ => "Its last answer did not finish.",
        }
    }

    fn list(&self, all: &[Chat]) -> String {
        let lines = all.iter().rev().take(told::LISTED).map(|c| format!("- \"{}\", {}", c.title, told::day(c.updated_at)));
        format!("The other conversations of this project, newest first:\n{}", lines.collect::<Vec<_>>().join("\n"))
    }

    /// What was asked in one conversation, and its last answer. None when it has none yet.
    fn whole(&self, c: &Chat, room: usize) -> Result<Option<String>> {
        let all = self.all.store.messages(&c.id)?;
        let Some(n) = all.iter().rposition(|m| m.role == "assistant" && !m.body.trim().is_empty()) else { return Ok(None) };
        let questions: Vec<&str> = all[..n].iter().filter(|m| m.role == "user").map(|m| m.body.trim()).filter(|b| !b.is_empty()).collect();
        let (last, before) = questions.split_last().map_or(("", &[][..]), |(last, before)| (*last, before));
        let before: String = before[before.len().saturating_sub(QUESTIONS)..].iter().map(|q| format!("- {}\n", cut(q, 200))).collect();
        let before = if before.is_empty() { before } else { format!("Asked there before:\n{before}\n") };
        let said = told::result(&all[..=n], room.saturating_sub(before.len() + 1500).max(1000));
        Ok(Some(format!("{}\n\n{before}Asked last: {}\n\nAnswered:\n{said}", self.stands(c), cut(last, 1000)).trim().into()))
    }

    fn look(&self, words: &str, name: &str, room: usize) -> Result<Outcome> {
        let shown = json!({ "words": words, "name": name });
        if !self.all.store.looks_across()? {
            return Ok(Outcome::failed("Looking in other conversations is off.", shown));
        }
        let all = self.others()?;
        if all.is_empty() {
            return Ok(Outcome::done("There is no other conversation in this project that you can read.", shown));
        }
        let one = by_name(all.clone(), name);
        if one.is_none() && !name.is_empty() && words.is_empty() {
            return Ok(Outcome::failed(format!("There is no conversation called \"{name}\". {}", self.list(&all)), shown));
        }
        if !words.is_empty() {
            let scope = Scope { project: &self.project, but: &self.chat, online: self.cloud };
            let found = find::asked(&self.all.store, &scope, words, one.as_ref().map(|c| c.id.as_str()))?;
            if !found.is_empty() {
                let mut names: Vec<&str> = found.iter().map(|p| p.said.title.as_str()).collect();
                names.dedup();
                let shown = match &one {
                    Some(c) => json!({ "words": words, "name": c.title, "chat": c.id }),
                    None => json!({ "words": words, "names": names, "chat": found[0].said.chat }),
                };
                let more = "To read what was last asked and answered in one of them, give its name alone.";
                let text = format!("Newest first. When two don't agree, the newest is right.\n{}\n\n{more}", cut(&told::passages(&found), room));
                return Ok(Outcome::done(text, shown).later(format!("You searched the other conversations for \"{words}\". Search again if you need it.")));
            }
        }
        let Some(c) = one else {
            return Ok(Outcome::done(if words.is_empty() { self.list(&all) } else { format!("Nothing about \"{words}\" was said there. {}", self.list(&all)) }, shown));
        };
        let shown = json!({ "words": words, "name": c.title, "chat": c.id });
        Ok(match self.whole(&c, room)? {
            Some(text) => Outcome::done(text, shown).later(format!("You read \"{}\". Read it again if you need it.", c.title)),
            None => Outcome::failed(format!("\"{}\" has written nothing yet. {}", c.title, self.stands(&c)), shown),
        })
    }
}

#[async_trait]
impl Tool for Search {
    fn deed(&self) -> Deed {
        Deed::Looked
    }

    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: SEARCH,
            // no names here: they change all the time, and a local model would read the whole chat again each time
            about: "Searches what was said in the other conversations of this project. Only for when the person asks about another conversation, or about something said before that is not in this one. Give the words to look for. To read one conversation, give its name instead. With neither, it lists them.".into(),
            inputs: json!({ "type": "object", "properties": { "words": { "type": "string" }, "name": { "type": "string" } } }),
        }
    }

    fn starting(&self, inputs: &Value) -> Value {
        json!({ "words": inputs["words"].as_str().unwrap_or(""), "name": inputs["name"].as_str().unwrap_or("") })
    }

    /// Another conversation may have more in it meanwhile.
    fn repeats(&self) -> bool {
        true
    }

    async fn run(&self, inputs: Value, at: &At<'_>) -> Outcome {
        let text = |key: &str| inputs[key].as_str().unwrap_or("").trim().to_string();
        let (words, name) = (text("words"), text("name"));
        self.look(&words, &name, at.room).unwrap_or_else(|p| Outcome::failed(format!("It could not be read ({}).", p.code), json!({ "words": words, "name": name })))
    }
}
