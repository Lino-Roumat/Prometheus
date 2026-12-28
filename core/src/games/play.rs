//! Trying out a game in a chat. The screen puts the answer together with what was there before, opens the game where
//! nobody sees it, plays it and says how that went. A model that forgets is reminded, like in a project's folder.

use super::ready::GUIDE;
use super::{KIT, TRY};
use crate::agent::tried::{cut, told, Tried, RETURNED};
use crate::agent::{spec, word};
use crate::events::{Event, Tell};
use crate::screens::Screens;
use crate::store::Store;
use crate::tools::{At, Deed, Missing, Outcome, Tool, ToolSpec};
use async_trait::async_trait;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

const PATIENCE: Duration = Duration::from_secs(90);

/// How a game went that a screen opened.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Played {
    /// None when there is no game in the chat.
    pub tried: Option<Tried>,
    /// The first lines of changes that have no place in it.
    pub missed: Vec<String>,
}

pub struct TryGame {
    store: Arc<Store>,
    screens: Arc<Screens<Played>>,
    tell: Tell,
    /// One of the kit was there before this answer.
    there: bool,
    /// What the person has of their own.
    own: String,
}

impl TryGame {
    pub fn new(store: Arc<Store>, screens: Arc<Screens<Played>>, tell: Tell, there: bool, own: String) -> TryGame {
        TryGame { store, screens, tell, there, own }
    }
}

/// It wrote something that can be played, or a change to that.
fn writes(said: &str) -> bool {
    said.contains("<<<<<<< SEARCH") || said.lines().any(|l| l.trim_start().to_lowercase().starts_with("```html"))
}

#[async_trait]
impl Tool for TryGame {
    fn deed(&self) -> Deed {
        Deed::Looked
    }

    fn spec(&self) -> ToolSpec {
        let inputs = json!({
            "script": { "type": "string", "description": "JavaScript that plays it and returns what you want to know, such as: await press('ArrowRight', 800); await press('Space'); await wait(500); return look()" },
        });
        spec(TRY, "Plays the game of this chat out of sight, with the changes in your answer, and says what goes wrong and what is where. With a script you check that a change does what it should.", inputs, &[])
    }

    fn hint(&self) -> String {
        if self.there { format!("There is a game in this chat that loads {KIT}.\n{}{}", *GUIDE, self.own) } else { String::new() }
    }

    fn starting(&self, i: &Value) -> Value {
        json!({ "itself": i["itself"] == true })
    }

    // after a repair the same is right again
    fn repeats(&self) -> bool {
        true
    }

    async fn run(&self, i: Value, at: &At<'_>) -> Outcome {
        let mut shown = self.starting(&i);
        let script = Some(word(&i, "script").to_string()).filter(|s| !s.is_empty());
        let scripted = script.is_some();
        let Ok(answer) = self.store.message(at.message_id) else { return Outcome::failed("The answer is gone.", shown) };
        let event = |ask| Event::TryGame { ask, chat_id: at.chat_id.into(), message_id: at.message_id.into(), body: answer.body, script };
        let Some(played) = self.screens.ask(&self.tell, PATIENCE, event).await else {
            shown["unopened"] = json!(true);
            return Outcome::done("The game could not be opened just now, so it is not known whether it works. Say so at the end.", shown);
        };
        let Some(tried) = played.tried else {
            return Outcome::failed("There is no game in this chat yet. Begin one with start_game, or write it as one ```html file.", shown);
        };
        let (mut said, mut well) = told("The game", scripted, &tried);
        if !played.missed.is_empty() {
            well = false;
            let all: String = played.missed.iter().map(|m| format!("\n- {}", cut(m, 200))).collect();
            said = format!("These changes were left out, because their SEARCH lines are not exactly in the game, or are in it more than once:{all}\nWrite them again with the lines as they are in the game now. Everything else is in.\n\n{said}");
        }
        (shown["trouble"], shown["played"]) = (json!(tried.trouble.iter().chain(&tried.broke).chain(&played.missed).collect::<Vec<_>>()), json!(scripted));
        if let Some(r) = &tried.returned {
            shown["returned"] = json!(cut(r, RETURNED));
        }
        let end = if well { Outcome::done(said, shown) } else { Outcome::failed(said, shown) };
        end.with_picture(tried.picture())
    }

    async fn missing(&self, said: &str) -> Option<Missing> {
        writes(said).then(|| Missing::Use(vec![json!({ "itself": true })]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_can_be_played_is_tried() {
        assert!(writes("Here:\n```html\n<p>") && writes("```HTML game\n"));
        assert!(writes("```html\n<<<<<<< SEARCH\n"));
        assert!(!writes("The bees are slower now.") && !writes("Use ```html for that"));
    }
}
