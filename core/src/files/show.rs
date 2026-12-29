//! Puts a file of the project in front of the person, and gives the model its words when it doesn't have them. To look
//! something up for itself, a model has `read.rs`.

use super::made::{CRAFTS, MADE};
use super::{shown, Found, Shelf, HINT};
use crate::agent::ROUNDS;
use crate::tools::{At, Deed, Outcome, Tool, ToolSpec};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::Arc;

pub struct Show(pub Arc<Shelf>);

#[async_trait]
impl Tool for Show {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "show_project_file",
            about: "Opens a file of this project for the person. Use it only when they ask to see, open or look at one.".into(),
            inputs: json!({ "type": "object", "properties": {
                "name": self.0.which(),
            }, "required": ["name"] }),
        }
    }

    fn hint(&self) -> String {
        if self.0.made.is_empty() { HINT.into() } else { format!("{HINT} {MADE} {CRAFTS}") }
    }

    /// Stands for all of the tools here. A page is changed one place at a time, so a job takes as many as in a folder.
    fn rounds(&self) -> usize {
        ROUNDS
    }

    fn deed(&self) -> Deed {
        Deed::Looked
    }

    fn starting(&self, inputs: &Value) -> Value {
        json!({ "did": "show", "name": inputs["name"].as_str().unwrap_or("") })
    }

    async fn run(&self, inputs: Value, at: &At<'_>) -> Outcome {
        let file = match self.0.find(&inputs, at) {
            Ok(Found::File(f)) => f,
            Ok(Found::Made(c)) => return self.0.show_made(&c, &inputs, at).await.unwrap_or_else(|said| Outcome::failed(said, self.starting(&inputs))),
            Err(said) => return Outcome::failed(said, self.starting(&inputs)),
        };
        let (name, mut shown) = (&file.info.name, shown(&file.info, "show"));
        let seen = format!("The person sees {name} now.");
        match self.0.words_for(&file, &inputs, at, &mut shown) {
            Some(read) => Outcome::done(format!("{seen} This is what it says, for you. Don't repeat it.\n\n{read}"), shown).later(format!("You showed {name} to the person.")),
            None => Outcome::done(format!("{seen} You know what is in it, and they can read it themselves, so don't repeat it."), shown),
        }
    }
}
