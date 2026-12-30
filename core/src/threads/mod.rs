//! Work that is shared out inside a project. A chat gives jobs to threads, each a chat of its own with a memory
//! of its own, and what they find comes back to it. All conversations of a project are equal: each can start threads,
//! ask another one for something, and tell the others of a change. Unless the person chose otherwise, they see the
//! list before a new thread starts.
//! Nothing here can go on for ever. No chat gets a job from one that waits for it, nobody waits more than `DEEPEST`
//! deep, only so many jobs are given without a word from the person, and an answer that is told something while it is
//! written may pass on one more thing at most.
//! - `asks.rs`: when the person is asked before anything of this happens.
//! - `give.rs`: the tool that shares work out.
//! - `ask.rs`: a thread asks the chat that gave it its job, and what is decided there comes back to it.
//! - `tell.rs`: the tool that tells other conversations of a change.
//! - `search.rs`: the tool that looks in the other conversations.
//! - `find.rs`: what was said there and fits a question, also without the tool. `telling.rs`: the words it goes by.
//! - `bring.rs`: results on their way back, and stopping or going on.
//! - `told.rs`: what models are told of all this.

pub(crate) mod ask;
pub(crate) mod asks;
mod bring;
mod decisions;
pub(crate) mod find;
mod give;
#[cfg(test)]
mod sample;
mod search;
mod tell;
mod telling;
pub(crate) mod told;

pub(crate) use search::SEARCH;
pub(crate) use telling::speaks_of;

use crate::chat::{Answers, Job};
use crate::models::{Model, Place};
use crate::problem::Result;
use crate::store::{Chat, Message, JOB};
use crate::tools::Tools;
use std::sync::Arc;

/// The name of its kit, see `core/src/tools/more.rs`.
pub(crate) const KIT: &str = "threads";

/// When a model that works in a folder needs them. There, only one chat at a time can change files, so sharing work
/// out is nothing it should think of by itself.
pub(crate) const ABOUT: &str = "threads or agents that do parts of the work in conversations of their own";

/// A chat that so many others wait for, each for the next, does its work itself.
const DEEPEST: usize = 3;

/// A job that is to be shared out again says so with one of these. They are the same in most languages.
const AGAIN: [&str; 2] = ["thread", "agent"];

/// Giving work to other chats of the project. A job was cut to size already, so it is done right there, unless it says
/// otherwise: small models read "use threads" in what the person asked for, and would start them in every thread.
pub(crate) fn offered(all: &Answers, chat: &Chat, model: &Model, effort: &str, history: &[Message]) -> Result<Tools> {
    if chat.project_id.is_none() || !model.tools || all.store.depth(&chat.id)? >= DEEPEST {
        return Ok(vec![]);
    }
    let job = on_job(history);
    if job.is_some_and(|m| !AGAIN.iter().any(|w| m.body.to_lowercase().contains(w))) {
        return Ok(vec![]);
    }
    Ok(vec![Arc::new(give::Give { all: all.clone(), chat: chat.clone(), model: model.clone(), effort: effort.into(), on_job: job.is_some() })])
}

/// The job this chat is on. None when the person was the last one to ask for something.
fn on_job(history: &[Message]) -> Option<&Message> {
    history.iter().rfind(|m| m.is_from_person() || m.written_by.as_deref() == Some(JOB)).filter(|m| !m.is_from_person())
}

/// Looking in the other chats of the project, as soon as there is one. Every chat in it gets this at once, also one
/// that works in a folder: a model that has to ask for the tool first says that it knows nothing instead.
pub(crate) fn searching(all: &Answers, chat: &Chat, model: &Model) -> Result<Tools> {
    let Some(project) = chat.project_id.as_ref().filter(|_| model.tools) else { return Ok(vec![]) };
    let cloud = model.place == Place::Cloud;
    if !all.store.looks_across()? || all.store.conversations(project, &chat.id, cloud)?.is_empty() {
        return Ok(vec![]);
    }
    Ok(vec![Arc::new(search::Search { all: all.clone(), project: project.clone(), chat: chat.id.clone(), cloud })])
}

/// Telling the other chats of the project something. One that is on a job has its answer for that, and the chat that
/// gets it can tell the others.
pub(crate) fn telling(all: &Answers, chat: &Chat, model: &Model, history: &[Message]) -> Result<Tools> {
    let Some(project) = chat.project_id.as_ref().filter(|_| model.tools && on_job(history).is_none()) else { return Ok(vec![]) };
    let cloud = model.place == Place::Cloud;
    if all.store.conversations(project, &chat.id, cloud)?.is_empty() {
        return Ok(vec![]);
    }
    Ok(vec![Arc::new(tell::Tell { all: all.clone(), project: project.clone(), chat: chat.id.clone(), cloud })])
}

/// What this chat was told while it writes this answer, for the model. `end` when it thinks it is done.
pub(crate) fn meanwhile(job: &Job, end: bool) -> Result<Option<String>> {
    let cloud = job.model.place == Place::Cloud;
    let notes = job.all.store.hear(&job.answer, cloud, end)?;
    *job.hears.lock().unwrap() = notes.iter().map(|n| n.chat_id.clone()).collect();
    Ok(told::meanwhile(&notes, cloud, end))
}

/// The words of a model as a search that finds anything near them.
pub(crate) fn near(words: &str) -> String {
    telling::query(&telling::terms(words))
}

/// What a local model wrote goes to a cloud model only when the person takes it there.
fn stays_here(m: &Message, cloud: bool) -> bool {
    cloud && m.place == Some(Place::Local)
}

/// The thread a model means by a name, which it may have shortened.
fn by_name(all: Vec<Chat>, name: &str) -> Option<Chat> {
    let plain = |t: &str| t.trim().trim_matches(['"', '“', '”', '…']).to_lowercase();
    let wanted = plain(name);
    if wanted.is_empty() {
        return None;
    }
    // the newest one, when two have the same name
    let exact = all.iter().rev().find(|c| plain(&c.title) == wanted);
    let near = || Some(all.iter().filter(|c| plain(&c.title).contains(&wanted) || wanted.contains(&plain(&c.title))).collect::<Vec<_>>()).filter(|n| n.len() == 1).map(|n| n[0]);
    exact.or_else(near).cloned()
}
