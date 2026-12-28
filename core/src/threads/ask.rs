//! A thread that needs a decision asks the chat that gave it its job. That ends its answer. The chat above answers by
//! itself, or asks the person first, and its words bring the thread to go on. Meanwhile the others work on.

use super::told;
use crate::chat::{cut, Answers};
use crate::events::Event;
use crate::models::{Model, Place};
use crate::problem::Result;
use crate::store::{Brought, Chat, Message, NewAnswer, NewQuestion, State, StepState, JOB, QUESTIONS, REPLY};
use crate::tools::{At, Deed, Next, Outcome, Tool, ToolSpec, Tools};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::Arc;

pub(crate) const ASK: &str = "ask_coordinator";

/// How often one job may ask. Each time costs two answers, and small models would go on asking.
const MOST: usize = 2;
/// How long a question and a decision may be, in letters.
const QUESTION: usize = 1000;
const DECISION: usize = 4000;

/// When to ask. Try any change on a real small model: it must not ask about what it can choose itself.
const HINT: &str = "Your job was written by another chat. When it names something as already known or decided, such as a name, a date or a colour, but doesn't say what it is, call ask_coordinator first, before you write anything. What nobody has decided yet you choose yourself, without asking.";

pub struct Ask;

#[async_trait]
impl Tool for Ask {
    fn deed(&self) -> Deed {
        Deed::Looked
    }

    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: ASK,
            about: "Asks the chat that gave you this job for a decision or a fact that is missing. It knows what the person wants and can ask them. Put everything you need into one question. You go on with your job once the answer is there.".into(),
            inputs: json!({ "type": "object", "properties": { "question": { "type": "string" } }, "required": ["question"] }),
        }
    }

    fn hint(&self) -> String {
        HINT.into()
    }

    async fn run(&self, inputs: Value, _: &At<'_>) -> Outcome {
        let one = |v: &Value| v.as_str().map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty());
        // small models write a list now and then
        let all: Vec<String> = [&inputs["question"], &inputs["questions"]].into_iter().flat_map(|v| v.as_array().map_or_else(|| one(v).into_iter().collect(), |l| l.iter().filter_map(one).collect::<Vec<_>>())).collect();
        if all.is_empty() {
            return Outcome::failed("Nothing was asked. Give your question.", Value::Null);
        }
        Outcome::done("You asked. The answer comes with the next message.", json!({ "question": cut(&all.join(" "), QUESTION) })).next(Next::Over)
    }
}

/// Only for a job, and not for ever. What a model on this PC writes stays here, so both have to be on the same side.
pub(crate) fn offered(all: &Answers, chat: &Chat, model: &Model, history: &[Message]) -> Result<Tools> {
    let Some(from) = history.iter().rposition(|m| m.written_by.as_deref() == Some(JOB)) else { return Ok(vec![]) };
    let asked = history[from..].iter().filter(|m| m.written_by.as_deref() == Some(REPLY)).count();
    // the person took over
    let theirs = history[from..].iter().any(Message::is_from_person);
    let above = all.store.giver(&chat.id)?;
    let can = above.and_then(|c| c.model).and_then(|m| all.hub.model(&m).ok()).is_some_and(|m| m.place == model.place);
    Ok(if model.tools && can && !theirs && asked < MOST { vec![Arc::new(Ask)] } else { vec![] })
}

/// What an answer asked, in one line.
fn question(m: &Message) -> String {
    m.steps.iter().filter(|s| s.tool == ASK && s.state == StepState::Done).filter_map(|s| s.shown["question"].as_str()).collect::<Vec<_>>().join(" ")
}

impl Answers {
    /// The threads of this chat that wait for a decision, with the answers that ask.
    fn wondering(&self, giver: &str) -> Result<Vec<(Chat, Message)>> {
        let mut out = vec![];
        for c in self.store.given(giver, true)? {
            if c.asks && !self.busy(&c.id) && self.store.giver(&c.id)?.is_some_and(|g| g.id == giver) {
                out.extend(self.store.last_message(&c.id)?.map(|m| (c, m)));
            }
        }
        Ok(out)
    }

    /// Lets a chat decide what its threads ask, all of it at once. False when there is nothing to decide. The same is
    /// not asked twice by itself, whether it went wrong or could not be handed on, only `again`. The caller holds `one`.
    pub(super) fn decide(&self, giver: &str, again: bool) -> Result<bool> {
        let all = self.wondering(giver)?;
        if all.is_empty() {
            return Ok(false);
        }
        let last = self.store.last_message(giver)?;
        let tried = last.map(|m| self.store.task_of(&m.id)).transpose()?.flatten().filter(|q| q.written_by.as_deref() == Some(QUESTIONS));
        if !again && tried.is_some_and(|q| all.iter().all(|(_, m)| q.brings.iter().any(|b| b.answer.as_deref() == Some(&m.id)))) {
            return Ok(false);
        }
        let c = self.store.chat(giver)?;
        let model = c.model.as_deref().and_then(|m| self.hub.model(m).ok());
        let Some(model) = model.filter(|m| all.iter().all(|(_, a)| a.place == Some(m.place))) else {
            // nobody can, so each decides for itself
            for (thread, asks) in &all {
                self.settle(thread, asks, &c, None)?;
            }
            return Ok(true);
        };
        let body = all.iter().map(|(t, m)| format!("{}: {}", t.title, question(m))).collect::<Vec<_>>().join("\n");
        let brings: Vec<Brought> = all.into_iter().map(|(t, m)| Brought { thread: t.id, name: t.title, answer: Some(m.id) }).collect();
        let new = NewAnswer { model: &model, effort: &c.effort, web: c.web };
        let id = self.store.ask(giver, &NewQuestion { body: &body, written_by: Some(QUESTIONS), brings: &brings, ..NewQuestion::default() }, &new)?;
        self.begin(c.id.clone(), id.clone(), model, c.effort);
        // the threads that have not begun yet should hear of it first
        self.hold_threads(&c.id, &id)?;
        (self.tell)(Event::Begun { chat_id: c.id });
        Ok(true)
    }

    /// The last answer of a chat was a decision: the threads that asked go on with it, and those beside them that are
    /// not done yet hear of it too, so that they don't ask the same.
    pub(super) fn hand_down(&self, chat: &Chat) -> Result<()> {
        let _one = self.one.lock().unwrap_or_else(|e| e.into_inner());
        let Some(last) = self.store.last_message(&chat.id)?.filter(|m| m.state == State::Done && !chat.asks && !self.busy(&chat.id)) else { return Ok(()) };
        let Some(q) = self.store.task_of(&last.id)?.filter(|q| q.written_by.as_deref() == Some(QUESTIONS)) else { return Ok(()) };
        let (mut told, mut mixed) = (false, false);
        for (thread, asks) in self.wondering(&chat.id)? {
            if q.brings.iter().any(|b| b.answer.as_deref() == Some(&asks.id)) {
                self.settle(&thread, &asks, chat, Some(&last))?;
                told = true;
                // the words of a model on this PC must not go on under the name of one online
                mixed |= asks.place != last.place;
            }
        }
        if told && !mixed {
            let beside: Vec<String> = self.store.given(&chat.id, true)?.into_iter().filter(|c| self.busy(&c.id) && q.brings.iter().all(|b| b.thread != c.id)).map(|c| c.id).collect();
            self.store.tell(&beside, &last.id, &told::decided(&q.body, &last.body), false)?;
        }
        Ok(())
    }

    /// The thread goes on, with what was decided or without. The caller holds `one`.
    fn settle(&self, thread: &Chat, asks: &Message, above: &Chat, decision: Option<&Message>) -> Result<()> {
        let Some(model) = asks.model.as_deref().and_then(|m| self.hub.model(m).ok()) else { return Ok(()) };
        let stays = decision.is_some_and(|d| super::stays_here(d, model.place == Place::Cloud));
        let words = decision.filter(|_| !stays).map(|d| cut(d.body.trim(), DECISION)).unwrap_or_default();
        let brings = [Brought { thread: above.id.clone(), name: told::name(&above.title, above.main).into(), answer: decision.map(|d| d.id.clone()) }];
        let new = NewAnswer { model: &model, effort: &thread.effort, web: thread.web };
        let id = self.store.ask(&thread.id, &NewQuestion { body: &words, written_by: Some(REPLY), brings: &brings, ..NewQuestion::default() }, &new)?;
        self.begin(thread.id.clone(), id, model, thread.effort.clone());
        (self.tell)(Event::Begun { chat_id: thread.id.clone() });
        Ok(())
    }
}
