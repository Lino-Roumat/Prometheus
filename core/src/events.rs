//! What the app tells the screen without being asked.

use crate::agent::apps::Now;
use crate::problem::Problem;
use crate::store::{Chat, Project, Step};
use crate::update::Update;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

/// What is happening before the first word.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    /// Another answer is using the model app.
    Waiting,
    /// The model app was closed and is being opened.
    Opening,
    Loading,
    /// Finding context and tools or preparing a ready provider, before model inference.
    Preparing,
    /// The model request was sent; the provider has yet to stream visible output.
    Reading,
}

/// A tool the model is about to use, with what a step of it shows at first, as far as that is known.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Calling {
    pub tool: String,
    pub shown: Value,
}

#[derive(Serialize, Clone, Debug)]
#[serde(tag = "type", rename_all = "lowercase", rename_all_fields = "camelCase")]
pub enum Event {
    /// `behind` is the chat being answered first, while waiting. `from` are the other chats whose words the model gets
    /// to read now.
    Phase { chat_id: String, message_id: String, phase: Phase, behind: Option<String>, from: Vec<String> },
    /// New words, and where they go. A screen that missed some sees a gap and reads the chat again.
    Words { chat_id: String, message_id: String, body_at: usize, body: String, thinking_at: usize, thinking: String, thinking_ms: Option<i64> },
    /// Each completed thought ends at this many UTF-16 units and took this many milliseconds.
    Thoughts { chat_id: String, message_id: String, times: Vec<(usize, i64)> },
    /// The model writes down what it wants a tool to do, which takes long for a file. The step comes after it.
    Calling { chat_id: String, message_id: String, #[serde(flatten)] calling: Calling },
    /// New words of the page the model writes into a file of its build, and where they go. 0 begins it anew.
    Page { chat_id: String, message_id: String, path: String, at: usize, text: String },
    /// A step that began, went on or ended.
    Step { chat_id: String, message_id: String, step: Step },
    /// Prometheus began an answer by itself, so a screen that shows the chat reads it again.
    Begun { chat_id: String },
    Finished { chat_id: String, message_id: String },
    Chat { chat: Chat },
    /// Something new is known about the models, so the screen should ask for them again.
    Models,
    /// Something was remembered after this answer.
    Memory { chat_id: String, message_id: String },
    /// Something about a project changed without the person doing it.
    Project { project: Project },
    /// How much of a repository is on this PC, out of a hundred.
    Download { project_id: String, percent: usize },
    /// Something the person opened with Play, by the step that offered it. `trouble` is what it wrote last
    /// when it ended by itself and was not meant to.
    App { step: String, now: Now, trouble: Option<String> },
    /// The person changed something on another screen, a phone or the PC, so this one should ask again.
    Elsewhere,
    /// A model looks for something models made, which only a screen can find. It answers with `creations_found`.
    /// With a project only what was made there, its code too, and of `whole` also what it says.
    Creations { ask: String, project_id: Option<String>, whole: Option<String> },
    /// These chats hold another version of a creation now, so a screen that shows one reads it again.
    Versions { chats: Vec<String> },
    /// Max wants to know whether the pages in this answer work. A screen opens them and answers with `creation_tried`.
    TryOut { ask: String, chat_id: String, message_id: String, body: String },
    /// The coding agent wants to know whether a page of the project works. A screen opens it, with `script` to play
    /// it, and answers with `page_tried`.
    /// `beside` when it is a page of a folder, which also gets the files there.
    /// `kept` when only one point of a plan is gone through, with what the page kept before it was closed.
    TryPage { ask: String, html: String, script: Option<String>, beside: bool, kept: Option<BTreeMap<String, String>> },
    /// Prometheus wants to play the games of an answer: those in its words so far, and the project's `files` it
    /// changed. A screen puts the pages together and answers with `creation_pages`.
    Made { ask: String, chat_id: String, message_id: String, body: String, files: Vec<String>, history: Option<Vec<String>> },
    /// Something about the phones that may come in changed. Only the PC hears this.
    Phones,
    /// A new version of Prometheus is on its way, or ready, or going in.
    Update { update: Update },
    Problem { problem: Problem },
}

pub type Tell = Arc<dyn Fn(Event) + Send + Sync>;
