//! A conversation tells others something, such as a decision that changed. Nothing starts by that: an answer that is
//! being written there takes it in, and a quiet conversation hears it with the next question. Two answers that are
//! written at the same time could go on telling each other things, so what one hears on the way it can pass on once.

use super::asks::Deed;
use super::by_name;
use crate::chat::Answers;
use crate::models::Place;
use crate::problem::Result;
use crate::store::{Chat, StepState};
use crate::tools::{At, Outcome, Tool, ToolSpec};
use async_trait::async_trait;
use serde_json::{json, Value};

const NAME: &str = "tell_conversations";
/// How long it may be, in letters. Every one of them pays for it.
const LONG: usize = 600;
/// When a name fits none of them, it hears the newest ones.
const NAMED: usize = 12;
/// What small models write instead of leaving out the names.
const ALL: [&str; 5] = ["all", "everyone", "all of them", "all conversations", "all threads"];

pub struct Tell {
    pub all: Answers,
    pub project: String,
    /// The chat that tells.
    pub chat: String,
    pub cloud: bool,
}

/// Who hears it, and who doesn't.
struct Found {
    to: Vec<Chat>,
    /// A model online answers there, and what this one writes stays here.
    away: Vec<Chat>,
    unknown: Vec<String>,
    /// All that this model may know of.
    known: Vec<Chat>,
}

impl Tell {
    /// Those a model on this PC may not write to, because a model online answers there.
    fn online(&self, c: &Chat) -> bool {
        !self.cloud && c.model.as_deref().and_then(|m| self.all.hub.model(m).ok()).is_some_and(|m| m.place == Place::Cloud)
    }

    fn find(&self, names: &[String]) -> Result<Found> {
        let store = &self.all.store;
        let known = store.conversations(&self.project, &self.chat, self.cloud)?;
        let (mut to, mut unknown) = (vec![], vec![]);
        for n in names {
            match by_name(known.clone(), n) {
                Some(c) if to.iter().any(|t: &Chat| t.id == c.id) => {}
                Some(c) => to.push(c),
                None => unknown.push(format!("\"{n}\"")),
            }
        }
        if names.is_empty() {
            // also those that this model may not read
            to = store.conversations(&self.project, &self.chat, false)?;
        }
        let (away, to) = to.into_iter().partition(|c| self.online(c));
        Ok(Found { to, away, unknown, known })
    }

    /// The person sees who would hear it, also those that this model may not know of. Returns the ones they said yes to,
    /// or None when nobody had to be asked.
    async fn ask(&self, words: &str, names: &[String], at: &At<'_>) -> Result<std::result::Result<Option<Vec<String>>, Outcome>> {
        let to = self.find(names)?.to;
        if to.is_empty() || !self.all.store.asks()?.before(Deed::Message) {
            return Ok(Ok(None));
        }
        let shown = json!({ "message": words, "names": [] });
        let mut question = shown.clone();
        question["ask"] = json!({ "what": "tell", "names": to.iter().map(|c| &c.title).collect::<Vec<_>>() });
        let reply = at.ask(question).await;
        Ok(if reply.yes { Ok(Some(to.into_iter().map(|c| c.id).collect())) } else { Err(Outcome::refused(&reply, shown)) })
    }

    /// This answer was told something while it was written, and it has told others something already.
    fn goes_round(&self, answer: &str) -> Result<bool> {
        let told = self.all.store.message(answer)?.steps.iter().any(|s| s.tool == NAME && s.state == StepState::Done);
        Ok(told && self.all.store.heard_since(answer)?)
    }

    async fn tell(&self, words: &str, names: &[String], at: &At<'_>) -> Result<Outcome> {
        if self.goes_round(at.message_id)? {
            return Ok(Outcome::failed("Nobody was told. You told others something already, and since then another conversation told you something. Going on like this could never end. Tell the person what is still open, so that they can decide.", Value::Null));
        }
        let allowed = match self.ask(words, names, at).await? {
            Ok(allowed) => allowed,
            Err(refused) => return Ok(refused),
        };
        let store = &self.all.store;
        // looked up again, because something may have gone or come while it asked
        let Found { mut to, away, unknown, known } = self.find(names)?;
        to.retain(|c| allowed.as_ref().is_none_or(|a| a.contains(&c.id)));
        let named = |all: &[Chat]| all.iter().filter(|c| known.iter().any(|k| k.id == c.id)).map(|c| format!("\"{}\"", c.title)).collect::<Vec<_>>().join(", ");
        let mut said = vec![];
        if !to.is_empty() {
            store.tell(&to.iter().map(|c| c.id.clone()).collect::<Vec<_>>(), at.message_id, words, true)?;
            let (now, later): (Vec<Chat>, Vec<Chat>) = to.iter().cloned().partition(|c| self.all.unsettled(c));
            if !now.is_empty() {
                said.push(format!("Told, and put into the work that is under way: {}.", named(&now)));
            }
            if !later.is_empty() {
                said.push(format!("Told, for the next question there: {}.", named(&later)));
                said.push("That is all it takes when they only had to know it. What they already made stays as it is: only when the person wants that changed now, give the work to that conversation with start_threads, under its name.".into());
            }
        }
        if !away.is_empty() {
            said.push(format!("Not told, because a model online answers there and what you write stays on this PC: {}.", named(&away)));
        }
        if !unknown.is_empty() {
            let names: Vec<String> = known.iter().rev().take(NAMED).map(|c| format!("\"{}\"", c.title)).collect();
            said.push(format!("There is no conversation called {}. These are there: {}.", unknown.join(", "), names.join(", ")));
        }
        let shown = json!({ "message": words, "names": to.iter().filter(|c| known.iter().any(|k| k.id == c.id)).map(|c| &c.title).collect::<Vec<_>>(), "count": to.len() });
        Ok(match (to.is_empty(), said.is_empty()) {
            (true, true) => Outcome::failed("There is no other conversation in this project yet.", shown),
            (true, false) => Outcome::failed(said.join(" "), shown),
            _ => Outcome::done(said.join(" "), shown),
        })
    }
}

#[async_trait]
impl Tool for Tell {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: NAME,
            about: "Tells other conversations of this project a decision or a change that matters for them. Use it when the person changes something that others build on, or asks you to tell them. It starts no work. Leave out names to tell all of them.".into(),
            inputs: json!({ "type": "object", "properties": {
                "message": { "type": "string", "description": "What is so now, in one or two sentences that make sense on their own." },
                "names": { "type": "array", "items": { "type": "string" } }
            }, "required": ["message"] }),
        }
    }

    fn starting(&self, inputs: &Value) -> Value {
        json!({ "message": inputs["message"].as_str().unwrap_or(""), "names": [] })
    }

    async fn run(&self, inputs: Value, at: &At<'_>) -> Outcome {
        let words = inputs["message"].as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
        if words.is_empty() {
            return Outcome::failed("Nobody was told. Give the message.", Value::Null);
        }
        // small models write one name without a list, or a list as text
        let list = inputs["names"].as_str().and_then(|t| serde_json::from_str::<Value>(t).ok()).unwrap_or_else(|| inputs["names"].clone());
        let names: Vec<String> = match &list {
            Value::Array(all) => all.iter().filter_map(Value::as_str).map(String::from).collect(),
            Value::String(one) => vec![one.clone()],
            _ => vec![],
        };
        let names: Vec<String> = names.into_iter().filter(|n| !n.trim().is_empty()).collect();
        let all = names.iter().any(|n| ALL.contains(&n.trim().to_lowercase().as_str()));
        let words: String = words.chars().take(LONG).collect();
        self.tell(&words, if all { &[] } else { &names }, at).await.unwrap_or_else(|p| Outcome::failed(format!("Nobody could be told ({}).", p.code), Value::Null))
    }
}
