//! Asking, asking again, and opening a chat. Part of `call`, see calls.rs.

use crate::build::{in_files, tidy};
use crate::calls::answer;
use crate::chat::{first_title, review};
use crate::models::Model;
use crate::problem::{Problem, Result};
use crate::store::{built_path, Goes, NewAnswer, NewChat, NewQuestion, State};
use crate::App;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::Path;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ask {
    /// None starts a new chat.
    chat_id: Option<String>,
    /// Where the new chat goes.
    project_id: Option<String>,
    text: String,
    #[serde(default)]
    files: Vec<String>,
    model: String,
    effort: String,
    /// The model may search the web. Never unless it is said.
    #[serde(default)]
    web: bool,
    /// The step that shows a new skill, when this question tries it before it is saved.
    skill_draft: Option<String>,
    desktop_draft: Option<String>,
}

/// Another try: an edited question when there is text, a new answer when there is none.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Again {
    message_id: String,
    text: Option<String>,
    model: String,
    effort: String,
    #[serde(default)]
    web: bool,
    /// The skill this answer and those after it do without.
    without: Option<String>,
}

/// What Prometheus answers by itself, without a model.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Ready {
    /// None starts a new chat with this title.
    chat_id: Option<String>,
    #[serde(default)]
    title: String,
    project_id: Option<String>,
    text: String,
    /// The answer.
    said: String,
    /// The one that is chosen now, and goes on with it when it is asked.
    model: Option<String>,
    #[serde(default)]
    effort: String,
    /// It is in a file in the folder of the chat, and not in the words of the answer.
    built: Option<Built>,
}

/// A file of a build that the person changed by hand.
#[derive(Deserialize)]
struct Built {
    /// The creation.
    id: String,
    /// What the screen shows of it.
    before: String,
    words: String,
}

impl App {
    /// A game to begin with, or numbers the person set with the sliders. It stands in the chat like any other answer,
    /// so a model knows of it, and it can be changed and undone in the same way.
    pub(crate) fn ready(&self, r: Ready) -> Result<Value> {
        let _one = self.answers.one.lock().unwrap_or_else(|e| e.into_inner());
        let (text, said) = (r.text.trim(), r.said.trim());
        if text.is_empty() || said.is_empty() || (r.chat_id.is_none() && r.title.trim().is_empty()) {
            return Err(Problem::new("bad_request"));
        }
        // a game can be begun before there is any model
        let model = r.model.as_ref().and_then(|key| self.hub.model(key).ok());
        let project = r.project_id.as_ref().map(|id| self.store.project(id)).transpose()?;
        // one that is off, or that this model can't use, is no reason to give nothing
        let skill = model.as_ref().and_then(|m| self.skill_for(text, m, project.as_ref(), None, in_files(&self.store, r.chat_id.as_deref(), m).unwrap_or(false)).ok().flatten());
        let question = NewQuestion { body: text, skill: skill.as_ref(), ..NewQuestion::default() };
        let goes = match &r.chat_id {
            Some(chat) => {
                self.answers.check_free(chat)?;
                Goes::Into(chat)
            }
            None => Goes::New { title: r.title.trim(), project: r.project_id.as_deref(), model: r.model.as_deref(), effort: &r.effort },
        };
        let Some(b) = r.built else { return self.show(&self.store.ready(&goes, &question, said)?) };
        let (Some(path), Some(owner)) = (built_path(&b.id), self.store.home_of(&b.id)?) else { return Err(Problem::new("bad_request")) };
        let agent = &self.agent;
        // a branch, or a folder that is gone from the PC, gets one with everything in it
        match self.store.works_in(&owner)? {
            Some(w) if Path::new(&w.folder).is_dir() => {}
            _ => drop(agent.begin_build(&owner, &tidy(&self.store.chat(&owner)?.title))?),
        }
        let words = agent.build_says(&owner, path)?;
        if words != b.before.replace("\r\n", "\n") {
            return Err(Problem::new("file_changed"));
        }
        let local = self.store.made_locally(&b.id)?;
        let chat = self.store.ready(&goes, &question, said)?;
        if let Some(answer) = self.store.last_answer(&chat)? {
            agent.write_build(&answer, &owner, path, &b.words, local)?;
        }
        self.show(&chat)
    }

    pub(crate) fn show(&self, id: &str) -> Result<Value> {
        let chat = self.store.chat(id)?;
        let mut messages = self.store.messages(id)?;
        let running = self.answers.catch_up(id, &mut messages);
        // it ended between the two looks, so its last words and what it changed are missing here
        if running.is_none() && messages.iter().any(|m| matches!(m.state, State::Running | State::Waiting)) {
            messages = self.store.messages(id)?;
        }
        let read_only = review::requested(&messages, chat.project_id.is_some());
        answer(json!({ "chat": chat, "messages": messages, "running": running, "versions": self.store.shown_versions(id)?, "readOnly": read_only }))
    }

    /// The button beside "Read-only". It counts from the newest question on, so that trying again works as well.
    pub(crate) fn allow_changes(&self, chat: &str) -> Result<Value> {
        {
            let _one = self.answers.one.lock().unwrap_or_else(|e| e.into_inner());
            self.answers.check_free(chat)?;
            if let Some(q) = self.store.messages(chat)?.iter().rfind(|m| review::says(m)) {
                self.store.allow_changes(&q.id)?;
            }
        }
        self.show(chat)
    }

    /// Refused before anything is saved, so the person's text and picture stay in the message box.
    fn check_pictures(&self, model: &Model, files: &[String]) -> Result<()> {
        for id in files {
            if !model.vision && self.store.file(id)?.info.kind == "image" {
                return Err(Problem::new("no_vision").app(&model.name));
            }
        }
        Ok(())
    }

    pub(crate) fn ask(&self, a: Ask) -> Result<Value> {
        // two questions pressed at once must not both get through
        let _one = self.answers.one.lock().unwrap_or_else(|e| e.into_inner());
        let text = a.text.trim();
        if text.is_empty() && a.files.is_empty() {
            return Err(Problem::new("bad_request"));
        }
        let model = self.hub.model(&a.model)?;
        self.check_pictures(&model, &a.files)?;
        let new = NewAnswer { model: &model, effort: &a.effort, web: a.web };
        let project = match (&a.chat_id, &a.project_id) {
            (Some(chat), _) => self.store.chat(chat)?.project_id,
            (None, new) => new.clone(),
        };
        let project = project.map(|id| self.store.project(&id)).transpose()?;
        let skill = self.skill_for(text, &model, project.as_ref(), a.skill_draft.as_deref(), in_files(&self.store, a.chat_id.as_deref(), &model)?)?;
        let file = a.files.first().map(|f| self.store.file(f)).transpose()?;
        // a list of chats that all begin with "/grill-me" says little
        let said = Some(crate::skills::rest(text, skill.as_ref())).filter(|r| !r.is_empty()).unwrap_or(text);
        let title = first_title(said, file.as_ref().map(|f| f.info.name.as_str()));
        let question = NewQuestion { desktop_draft: a.desktop_draft.as_deref(), body: text, files: &a.files, skill: skill.as_ref(), ..NewQuestion::default() };
        let (chat, id) = match a.chat_id {
            Some(chat) => {
                self.answers.check_free(&chat)?;
                self.store.name_branch(&chat, &title)?;
                // what threads found since the last question comes along with this one
                let brings = self.answers.brings(&chat, false)?;
                let id = self.store.ask(&chat, &NewQuestion { brings: &brings, ..question }, &new)?;
                (chat, id)
            }
            None => self.store.start_chat(&NewChat { title: &title, project: a.project_id.as_deref(), ..NewChat::default() }, &question, &new)?,
        };
        self.answers.begin(chat.clone(), id, model, a.effort);
        self.show(&chat)
    }

    pub(crate) fn again(&self, a: Again) -> Result<Value> {
        let _one = self.answers.one.lock().unwrap_or_else(|e| e.into_inner());
        let old = self.store.message(&a.message_id)?;
        self.answers.check_free(&old.chat_id)?;
        let model = self.hub.model(&a.model)?;
        let new = NewAnswer { model: &model, effort: &a.effort, web: a.web };
        let id = match a.text.as_deref().map(str::trim) {
            Some("") if old.files.is_empty() => return Err(Problem::new("bad_request")),
            Some(text) => {
                self.check_pictures(&model, &old.files.iter().map(|f| f.id.clone()).collect::<Vec<_>>())?;
                let project = self.store.chat(&old.chat_id)?.project_id.map(|id| self.store.project(&id)).transpose()?;
                let skill = self.skill_for(text, &model, project.as_ref(), None, in_files(&self.store, Some(&old.chat_id), &model)?)?;
                self.store.edit_question(&a.message_id, text, skill.as_ref(), &new)?
            }
            None => self.store.answer_again(&a.message_id, &new)?,
        };
        if let Some(name) = a.without {
            let mut without = self.store.message(&id)?.without;
            without.push(name);
            self.store.leave_out(&id, &without)?;
        }
        self.answers.begin(old.chat_id.clone(), id, model, a.effort);
        self.show(&old.chat_id)
    }

    /// The answer from before one that was not finished.
    pub(crate) fn bring_back(&self, answer: &str) -> Result<Value> {
        let chat = self.store.message(answer)?.chat_id;
        let gone = {
            let _one = self.answers.one.lock().unwrap_or_else(|e| e.into_inner());
            self.answers.check_free(&chat)?;
            self.store.bring_back(answer)?
        };
        self.answers.let_go(gone);
        self.show(&chat)
    }

    /// Deletes a question of the person with everything after it. With the first one the whole chat goes, and then
    /// there is nothing to show.
    pub(crate) async fn delete_message(&self, id: &str) -> Result<Value> {
        let m = self.store.message(id)?;
        let gone = {
            let _one = self.answers.one.lock().unwrap_or_else(|e| e.into_inner());
            self.answers.check_free(&m.chat_id)?;
            self.store.delete_message(id)?
        };
        let Some(gone) = gone else {
            self.answers.delete_chat(&m.chat_id).await?;
            return Ok(Value::Null);
        };
        self.answers.let_go(gone);
        self.show(&m.chat_id)
    }
}
