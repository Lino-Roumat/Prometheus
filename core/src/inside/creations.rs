//! What models made. Only the screen can find these in the answers (`src/panel/find.ts`), so it is asked.

use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;

/// Reading through thousands of answers takes a moment.
pub const PATIENCE: Duration = Duration::from_secs(20);
/// Before an answer begins, for the names of what was made in its project. Without a screen it goes on without them.
pub const SHORT: Duration = Duration::from_secs(5);

fn yes() -> bool {
    true
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Creation {
    pub id: String,
    pub name: String,
    /// Somebody gave it that name. Without one the screen calls it by its kind, such as "Flowchart".
    #[serde(default = "yes")]
    pub named: bool,
    /// "App or page", "Diagram", "Document" or "Code", as the screen calls it.
    pub kind: String,
    /// Empty for a file of a project whose chat is gone.
    pub chat_id: String,
    /// The project, when it is one of its files.
    #[serde(default)]
    pub project_id: Option<String>,
    /// When its last version was written.
    pub at: i64,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub archived: bool,
    /// It was changed in another chat than the one it was made in.
    #[serde(default)]
    pub shared: bool,
    /// "web", "diagram", "code" or "document".
    #[serde(default, rename = "is")]
    pub what: String,
    #[serde(default)]
    pub language: String,
    /// What it says now. Only of the one that was asked for.
    #[serde(default)]
    pub content: Option<String>,
}

impl Creation {
    /// Where the screen opens it.
    pub fn way(&self) -> Value {
        match (&self.project_id, self.id.strip_prefix("file/")) {
            (Some(project), Some(file)) => json!({ "project": project, "file": file }),
            _ => json!({ "chat": self.chat_id }),
        }
    }
}
