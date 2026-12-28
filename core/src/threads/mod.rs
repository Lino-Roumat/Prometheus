//! Work that is shared out inside a project. A chat gives jobs to threads, each a chat of its own with a memory
//! of its own, and what they find comes back to it. Most of this happens in the main chat, but a thread can do
//! the same. The person sees the list before anything starts.
//! - `give.rs`: the tool that shares work out.
//! - `search.rs`: the tool that looks in the other conversations.
//! - `find.rs`: what was said there and fits a question, also without the tool. `telling.rs`: the words it goes by.
//! - `bring.rs`: results on their way back, and stopping or going on.
//! - `told.rs`: what models are told of all this.

mod bring;
pub(crate) mod find;
mod give;
#[cfg(test)]
mod sample;
mod search;
mod telling;
pub(crate) mod told;

pub(crate) use search::SEARCH;

use crate::chat::Answers;
use crate::models::{Model, Place};
use crate::problem::Result;
use crate::store::{Chat, Message};
use crate::tools::Tools;
use std::sync::Arc;

/// When a model that works in a folder needs them. There, only one chat at a time can change files, so sharing work
/// out is nothing it should think of by itself.
pub(crate) const ABOUT: &str = "threads or agents that do parts of the work in conversations of their own";

/// A thread this far below the first chat does its work itself.
const DEEPEST: usize = 3;

/// Giving work to other chats of the project.
pub(crate) fn offered(all: &Answers, chat: &Chat, model: &Model, effort: &str) -> Result<Tools> {
    if chat.project_id.is_none() || !model.tools || !chat.main && all.store.depth(&chat.id)? >= DEEPEST {
        return Ok(vec![]);
    }
    Ok(vec![Arc::new(give::Give { all: all.clone(), chat: chat.clone(), model: model.clone(), effort: effort.into() })])
}

/// Looking in the other chats of the project, as soon as there is one. Every chat in it gets this at once, also one
/// that works in a folder: a model that has to ask for the tool first says that it knows nothing instead.
pub(crate) fn searching(all: &Answers, chat: &Chat, model: &Model) -> Result<Tools> {
    let Some(project) = chat.project_id.as_ref().filter(|_| model.tools) else { return Ok(vec![]) };
    let cloud = model.place == Place::Cloud;
    if all.store.conversations(project, &chat.id, cloud)?.is_empty() {
        return Ok(vec![]);
    }
    Ok(vec![Arc::new(search::Search { all: all.clone(), project: project.clone(), chat: chat.id.clone(), cloud })])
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
