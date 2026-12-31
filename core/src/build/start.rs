//! Where a build begins. Most of them do by themselves, from the words of the question. For the others there is a tool,
//! and with it the model gets everything it needs to go on in the same answer.

use super::{can, changes, is_new, name, wants};
use crate::agent::{spec, word, Session};
use crate::chat::Answers;
use crate::eyes;
use crate::models::{Model, Place};
use crate::problem::Result;
use crate::skills;
use crate::store::{Chat, Message, Store};
use crate::tools::{At, Outcome, Tool, ToolSpec, Tools};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

/// Try any change on a real model, on plain questions too: it must not begin one for a piece of code.
const ABOUT: &str = "Begins a new app, game or website for the person: makes a folder for it, and gives you the tools to write and try it. Call it first when they ask for something they can open and use. Not for a question, a text, or a piece of code they want to copy.";

/// Something was made in the words of an answer. That chat goes on in this way.
pub(crate) fn in_words(history: &[Message]) -> bool {
    history.iter().any(|m| m.role == "assistant" && eyes::has_page(&m.body))
}

/// The model writes files in this chat, or will when a new game or app is asked for.
pub(crate) fn in_files(store: &Store, chat: Option<&str>, model: &Model) -> Result<bool> {
    let Some(chat) = chat else { return Ok(can(model)) };
    Ok(model.tools && store.works_in(chat)?.is_some() || can(model) && !in_words(&store.messages(chat)?))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Game,
    App,
}

/// What the last question has to do with building.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Build {
    pub what: What,
    /// Nothing is there yet. Otherwise something that is there is changed.
    pub begins: bool,
}

fn new_game(q: &Message) -> bool {
    skills::wants_a_game(&q.body) || q.skill.as_ref().is_some_and(|s| s.name == skills::GAME)
}

/// None for a question that asks for no work on a build, also where one is. `there` when the chat has a folder with it.
pub(crate) fn asked(history: &[Message], there: bool) -> Option<Build> {
    let there = there || in_words(history);
    let begins = if there { None } else { begins(history) };
    if begins.is_none() && !(there && history.last().is_some_and(|q| q.is_from_person() && (changes(&q.body) || is_new(&q.body)))) {
        return None;
    }
    let game = history.iter().any(|m| m.is_from_person() && new_game(m)) || eyes::has_game(history);
    Some(Build { what: if game { What::Game } else { What::App }, begins: begins.is_some() })
}

/// The question a new build is for, if there is one.
fn begins(history: &[Message]) -> Option<&Message> {
    let new = |q: &&Message| q.is_from_person() && (is_new(&q.body) || new_game(q));
    let (last, before) = history.split_last()?;
    // the model wanted to know something first, and this says it
    let answered = || {
        let (answer, before) = before.split_last()?;
        before.last().filter(|_| last.is_from_person() && answer.body.trim_end().ends_with('?')).filter(new)
    };
    Some(last).filter(new).or_else(answered)
}

/// Before an answer: makes the folder when a new game or app is asked for, and brings back one that is gone from the
/// PC, or that a branch or an import never had. True when it was made for this question.
pub(crate) fn prepare(all: &Answers, chat: &Chat, model: &Model, history: &[Message]) -> Result<bool> {
    let agent = &all.toolbox.agent;
    if let Some(works) = all.store.works_in(&chat.id)? {
        let Some(owner) = works.chat else { return Ok(false) };
        let folder = Path::new(&works.folder);
        if folder.is_dir() {
            agent.catch_up(&owner)?;
        } else {
            agent.begin_build(&owner, &wants::tidy(&folder.file_name().unwrap_or_default().to_string_lossy()))?;
        }
        return Ok(false);
    }
    if all.store.built(&chat.id)?.iter().any(|b| !b.deleted) {
        return agent.begin_build(&chat.id, &wants::tidy(&chat.title)).map(|_| false);
    }
    let Some(question) = begins(history).filter(|_| can(model) && !in_words(history)) else { return Ok(false) };
    // without a folder it is made in the answer, as a small model does
    Ok(agent.begin_build(&chat.id, &name(&question.body)).is_ok())
}

pub(crate) struct Start {
    all: Answers,
    chat: Chat,
    local: bool,
    now: Mutex<Now>,
}

#[derive(Default)]
struct Now {
    session: Option<Arc<Session>>,
    fresh: Tools,
}

impl Start {
    /// For a chat that builds nothing yet.
    pub fn offered(all: &Answers, chat: &Chat, model: &Model, history: &[Message]) -> Result<Tools> {
        let fits = can(model) && history.last().is_some_and(Message::is_from_person) && !in_words(history) && all.store.works_in(&chat.id)?.is_none();
        Ok(if fits { vec![Arc::new(Start { all: all.clone(), chat: chat.clone(), local: model.place == Place::Local, now: Mutex::default() })] } else { vec![] })
    }

    fn now(&self) -> MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[async_trait]
impl Tool for Start {
    fn spec(&self) -> ToolSpec {
        spec("start_building", ABOUT, json!({ "name": { "type": "string", "description": "What it is called, in two or three words of the person's language" } }), &["name"])
    }

    fn starting(&self, inputs: &Value) -> Value {
        json!({ "name": word(inputs, "name") })
    }

    async fn run(&self, inputs: Value, _: &At<'_>) -> Outcome {
        if self.now().session.is_some() {
            return Outcome::failed("The folder is there already. Go on in it with write_file.", self.starting(&inputs));
        }
        let agent = &self.all.toolbox.agent;
        let called = wants::tidy(word(&inputs, "name"));
        let begun = agent.begin_build(&self.chat.id, &called).and_then(|_| {
            let works = self.all.store.works_in(&self.chat.id)?.ok_or_else(|| crate::problem::Problem::new("folder_missing"))?;
            agent.session(works, self.local)
        });
        let session = match begun {
            Ok(session) => session,
            Err(p) => return Outcome::failed(format!("The folder could not be made ({}). Write it as one ```html page in your answer instead.", p.code), json!({ "name": called })),
        };
        let tools = agent.tools(&session, &self.chat);
        let names = tools.iter().map(|t| t.spec().name).collect::<Vec<_>>().join(", ");
        let said = format!("The folder is there. You have these tools now: {names}. Go on with them at once.\n\n{}", session.hint());
        let mut now = self.now();
        (now.session, now.fresh) = (Some(session), tools);
        Outcome::done(said, json!({ "name": called })).later("You began to build it in a folder of its own.")
    }

    fn brings(&self) -> Tools {
        std::mem::take(&mut self.now().fresh)
    }

    fn began(&self) -> Option<Arc<Session>> {
        self.now().session.clone()
    }

    async fn ended(&self, message_id: &str) {
        let Some(session) = self.now().session.take() else { return };
        if let Err(problem) = session.end(message_id).await {
            (self.all.tell)(crate::events::Event::Problem { problem });
        }
        let _ = self.all.store.chat(&self.chat.id).and_then(|c| self.all.toolbox.agent.drop_empty(&c));
    }
}
