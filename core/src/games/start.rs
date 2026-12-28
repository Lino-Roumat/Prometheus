//! Beginning a game with a ready one, in the answer or in the project's folder.

use super::ready::{Ready, ALL, GUIDE, LOOKS};
use super::{kit, Parts, KIT, START};
use crate::agent::{spec, word, Session};
use crate::tools::{At, Deed, Outcome, Tool, ToolSpec};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::Arc;

pub struct StartGame {
    /// None in a chat, where the game stands in the answer.
    pub folder: Option<(Arc<Session>, Parts)>,
    /// There is one already, so the model has to know the kit from the start.
    pub there: bool,
    /// What the person has of their own.
    pub own: String,
}

/// A game may take this many times the room of another result, because half of one would only be changed wrongly.
const MORE: usize = 2;

const IN_CHAT: &str = "Write only the lines that change, each place in a block like this:\n\n```html\n<<<<<<< SEARCH\nthe lines to change, copied exactly\n=======\nthe new lines\n>>>>>>> REPLACE\n```\n\nThen say in one or two sentences what one does in the game. If it is already what I asked for, only say that. Never write the whole game again.";

/// Said again at the end, because a small model has read a whole game since it was asked.
fn wish(i: &Value) -> String {
    let changes = word(i, "changes").trim();
    if changes.is_empty() { "Now change it into what I asked for.".into() } else { format!("Now change it into what I asked for: {}.", changes.trim_end_matches('.')) }
}

#[async_trait]
impl Tool for StartGame {
    fn deed(&self) -> Deed {
        if self.folder.is_some() { Deed::Made } else { Deed::Acted }
    }

    fn spec(&self) -> ToolSpec {
        let kinds: Vec<String> = ALL.iter().map(|r| format!("{}: {}", r.kind, r.about)).collect();
        let mut inputs = json!({
            "kind": { "type": "string", "enum": ALL.iter().map(|r| r.kind).collect::<Vec<_>>(), "description": kinds.join(". ") },
            "look": { "type": "string", "enum": LOOKS },
            "title": { "type": "string", "description": "The name of the game" },
            "changes": { "type": "string", "description": "All that has to be different from the ready game to be what was asked for, in one or two sentences: the hero, the things, the place, the rules, the words" },
        });
        if self.folder.is_some() {
            inputs["file"] = json!({ "type": "string", "description": "Where it goes. index.html when left out" });
        }
        let place = if self.folder.is_some() { "into the project" } else { "into your answer" };
        spec(START, &format!("Puts a game that already works {place}, with pictures, sounds, music and levels. Begin every new game with it when one of its kinds comes near, then change it. Write another kind of game, such as cards or snake, yourself."), inputs, &["kind", "changes"])
    }

    fn hint(&self) -> String {
        if self.there && self.folder.is_some() { format!("{KIT} in the project is a kit for games. Never open or change it.\n{}{}", *GUIDE, self.own) } else { String::new() }
    }

    fn starting(&self, i: &Value) -> Value {
        json!({ "kind": word(i, "kind"), "title": word(i, "title") })
    }

    async fn run(&self, i: Value, at: &At<'_>) -> Outcome {
        let mut shown = self.starting(&i);
        let Some(ready) = Ready::of(word(&i, "kind")) else {
            return Outcome::failed(format!("There is no ready game of this kind. There are: {}.", ALL.iter().map(|r| r.kind).collect::<Vec<_>>().join(", ")), shown);
        };
        let page = ready.page(word(&i, "look"), word(&i, "title"));
        let guide = if self.there { String::new() } else { format!("{}{}", *GUIDE, self.own) };
        let Some((session, parts)) = &self.folder else {
            let block = format!("```html\n{}\n```", page.trim_end());
            let whole = format!("This game is in your answer now, and I can already play it:\n\n{block}\n\n{guide}\n\n{} {IN_CHAT}", wish(&i));
            let said = if whole.len() > at.room * MORE { "A ready game is in your answer now, and I can already play it. Say in one or two sentences what one does in it, and ask what should be different.".into() } else { whole };
            return Outcome::done(said, shown).later("The ready game stands in the answer.").adds(block);
        };
        let file = Some(word(&i, "file")).filter(|f| !f.is_empty()).unwrap_or("index.html").to_string();
        let Some(kit) = kit(parts) else { return Outcome::failed("The kit for games is missing in this installation of Prometheus.", shown) };
        shown["path"] = json!(file);
        let made = session.start_page(&file, page.clone(), KIT, kit, &shown, at).await;
        if made.state != crate::tools::StepState::Done {
            return made;
        }
        let said = format!("{file} and {KIT} are in the project now, and the game works. Never open or change {KIT}. This is {file}:\n\n{page}\n\n{guide}\n\n{} Do it in {file} with edit_file, then play it with try_page.", wish(&i));
        Outcome { said: if said.len() > at.room * MORE { format!("{file} and {KIT} are in the project now, and the game works. Never open {KIT}. Read {file} in parts before you change it.") } else { said }, ..made }.later(format!("{file} and {KIT} were made from the ready game."))
    }
}
