//! The person changes a file of a project in Prometheus itself, such as the picture of a hero in a game. No model is
//! asked, and the file keeps what it said before like after any other change.

use crate::events::Event;
use crate::problem::{Problem, Result};
use crate::store::new_id;
use crate::App;
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct ByHand {
    id: String,
    /// What the screen shows of it, with "\n" at the line ends.
    before: String,
    words: String,
}

impl App {
    pub(crate) fn change_file(&self, c: ByHand) -> Result<()> {
        let file = self.store.file(&c.id)?;
        let was = super::words(&file).map_err(|_| Problem::new("bad_request"))?;
        let text = file.text.as_deref().unwrap_or_default();
        let new = if text.contains("\r\n") { c.words.replace("\r\n", "\n").replace('\n', "\r\n") } else { c.words };
        // a model may have changed it since the person opened it
        if was != c.before.replace("\r\n", "\n") || self.store.rewrite_file(&c.id, text, &new, &new_id())?.is_none() {
            return Err(Problem::new("file_changed"));
        }
        for project in self.store.projects()?.into_iter().filter(|p| p.files.iter().any(|f| f.id == c.id)) {
            (self.answers.tell)(Event::Project { project });
        }
        Ok(())
    }
}
