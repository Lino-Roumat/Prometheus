//! Gives the model the words of a file, and the person sees nothing of it but a line in the steps. Before there was
//! this, `show.rs` was the only way to read, so every file that a model looked into stood in the chat.

use super::{shown, Found, Shelf};
use crate::agent::number;
use crate::agent::text::part;
use crate::store::StoredFile;
use crate::tools::{At, Deed, Outcome, Tool, ToolSpec};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::Arc;

pub struct Read(pub Arc<Shelf>);

impl Shelf {
    /// What a model is given of a file, and what the step keeps of that in `shown`. None when it has all of it already.
    pub(super) fn words_for(&self, file: &StoredFile, inputs: &Value, at: &At<'_>, shown: &mut Value) -> Option<String> {
        let (line, character) = (number(inputs, "from_line"), number(inputs, "from_char"));
        if file.text.is_none() && file.zip.is_none() || self.known(at.message_id, &file.info) && line.is_none() && character.is_none() {
            return None;
        }
        let name = &file.info.name;
        let inside = file.texts().into_iter().map(|(name, text)| format!("{name}:\n{text}")).collect::<Vec<_>>().join("\n\n");
        let words = file.text.as_deref().unwrap_or(&inside);
        Some(part(name, words, line, character, None, at.room).map_or(format!("{name} is empty."), |p| { p.record(shown, words); p.said }))
    }
}

#[async_trait]
impl Tool for Read {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "read_project_file",
            about: "Reads a file of this project, for you alone. Use it when you need to know what is in one.".into(),
            inputs: json!({ "type": "object", "properties": {
                "name": self.0.which(),
                "from_line": { "type": "integer", "description": "Only to read on in a long file" },
                "from_char": { "type": "integer", "minimum": 1, "description": "Only when you are told to" },
            }, "required": ["name"] }),
        }
    }

    fn deed(&self) -> Deed {
        Deed::Looked
    }

    fn starting(&self, inputs: &Value) -> Value {
        json!({ "did": "read", "name": inputs["name"].as_str().unwrap_or("") })
    }

    async fn run(&self, inputs: Value, at: &At<'_>) -> Outcome {
        let file = match self.0.find(&inputs, at) {
            Ok(Found::File(f)) => f,
            Ok(Found::Made(c)) => return self.0.read_made(&c, &inputs, at).await.unwrap_or_else(|said| Outcome::failed(said, self.starting(&inputs))),
            Err(said) => return Outcome::failed(said, self.starting(&inputs)),
        };
        let (name, mut shown) = (&file.info.name, shown(&file.info, "read"));
        match self.0.words_for(&file, &inputs, at, &mut shown) {
            Some(words) => Outcome::done(words, shown).later(format!("You read {name}.")),
            None if file.text.is_none() => Outcome::done(format!("{name} is a picture, so there are no words in it to read."), shown),
            None => Outcome::done(format!("You have all of {name} already: it stands with the files of the project."), shown),
        }
    }
}
