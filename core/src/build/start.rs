//! A model may request a workspace. Only an explicit guided build starts one before inference.

use super::{can, name, wants};
use crate::agent::{spec, word, Session};
use crate::chat::Answers;
use crate::eyes;
use crate::models::{Model, Place};
use crate::problem::Result;
use crate::store::{Chat, Message};
use crate::tools::{At, Outcome, Tool, ToolSpec, Tools};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

const ABOUT: &str = "Create a new workspace for a requested app, game or website. Earlier inline pages are not copied. Adds file and testing tools. Only for implementation, never for discussion, roadmaps or examples.";

/// Something was made in the words of an answer. That chat goes on in this way.
pub(crate) fn in_words(history: &[Message]) -> bool {
    history.iter().any(|m| m.role == "assistant" && eyes::has_page(&m.body))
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

/// Only a direct command on this turn opts into the bundled checklist and repair loop.
/// Previous builds, quoted examples and replies to questions never opt in.
pub(crate) fn command(history: &[Message]) -> Option<&str> {
    let q = history.last().filter(|q| q.is_from_person() && q.written_by.is_none() && !q.copied && q.skill.is_none())?;
    let (command, request) = q.body.trim().split_once(char::is_whitespace)?;
    (!request.trim().is_empty()).then_some(command)
}

pub(crate) fn asked(history: &[Message], there: bool) -> Option<Build> {
    let what = match command(history)? {
        "/build-game" => What::Game,
        "/build-app" => What::App,
        _ => return None,
    };
    Some(Build { what, begins: !there && !in_words(history) })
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
    if !can(model) || !asked(history, false).is_some_and(|b| b.begins) { return Ok(false) }
    let Some(question) = history.last() else { return Ok(false) };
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
    verify: Option<What>,
}

impl Start {
    /// For a chat that builds nothing yet.
    pub fn offered(all: &Answers, chat: &Chat, model: &Model, history: &[Message]) -> Result<Tools> {
        let fits = can(model) && history.last().is_some_and(Message::is_from_person) && all.store.works_in(&chat.id)?.is_none();
        Ok(if fits { vec![Arc::new(Start { all: all.clone(), chat: chat.clone(), local: model.place == Place::Local, now: Mutex::default() })] } else { vec![] })
    }

    fn now(&self) -> MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[async_trait]
impl Tool for Start {
    fn spec(&self) -> ToolSpec {
        spec("start_building", ABOUT, json!({ "name": { "type": "string", "description": "What it is called, in two or three words of the person's language" },
            "verify": { "type": "string", "enum": ["app", "game"], "description": "Optional automatic checklist, browser checks and repair loop. Omit for independent work." } }), &["name"])
    }

    fn starting(&self, inputs: &Value) -> Value {
        json!({ "name": word(inputs, "name") })
    }

    async fn run(&self, inputs: Value, _: &At<'_>) -> Outcome {
        if self.now().session.is_some() {
            return Outcome::failed("This chat already has a workspace.", self.starting(&inputs));
        }
        let verify = match inputs.get("verify") {
            None | Some(Value::Null) => None,
            Some(v) if v == "game" => Some(What::Game),
            Some(v) if v == "app" => Some(What::App),
            _ => return Outcome::failed("Use app or game for verify, or omit it.", Value::Null),
        };
        let agent = &self.all.toolbox.agent;
        let called = wants::tidy(word(&inputs, "name"));
        let begun = agent.begin_build(&self.chat.id, &called).and_then(|_| {
            let works = self.all.store.works_in(&self.chat.id)?.ok_or_else(|| crate::problem::Problem::new("folder_missing"))?;
            agent.session(works, self.local)
        });
        let session = match begun {
            Ok(session) => session,
            Err(p) => return Outcome::failed(format!("The folder could not be made ({}). Inline HTML output is available.", p.code), json!({ "name": called })),
        };
        let tools = agent.tools(&session, &self.chat);
        let names = tools.iter().map(|t| t.spec().name).collect::<Vec<_>>().join(", ");
        let said = format!("The folder is there. You have these tools now: {names}.\n\n{}", session.hint());
        let mut now = self.now();
        now.verify = verify;
        (now.session, now.fresh) = (Some(session), tools);
        Outcome::done(said, json!({ "name": called })).later("You began to build it in a folder of its own.")
    }

    fn brings(&self) -> Tools {
        std::mem::take(&mut self.now().fresh)
    }

    fn began(&self) -> Option<(Arc<Session>, Option<What>)> {
        let now = self.now();
        Some((now.session.clone()?, now.verify))
    }

    async fn ended(&self, message_id: &str) {
        let Some(session) = self.now().session.take() else { return };
        if let Err(problem) = session.end(message_id).await {
            (self.all.tell)(crate::events::Event::Problem { problem });
        }
        let _ = self.all.store.chat(&self.chat.id).and_then(|c| self.all.toolbox.agent.drop_empty(&c));
    }
}
