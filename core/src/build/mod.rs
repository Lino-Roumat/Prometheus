//! Whether a question starts or changes a game or an app.

use crate::store::Message;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Game,
    App,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Build {
    pub what: What,
    /// Nothing is there yet.
    pub begins: bool,
}

pub fn asked(history: &[Message], _has_folder: bool) -> Option<Build> {
    let q = history.last().filter(|q| q.role == "user")?;
    let words = q.body.to_lowercase();
    let there = history.iter().any(|m| m.role == "assistant" && crate::eyes::has_page(&m.body));
    if crate::skills::wants_a_game(&q.body) {
        return Some(Build { what: What::Game, begins: true });
    }
    if words.contains("make me") && words.contains(" app") {
        return Some(Build { what: What::App, begins: true });
    }
    (there && ["add ", "make ", "change "].iter().any(|w| words.starts_with(w))).then(|| Build { what: if crate::eyes::has_game(history) { What::Game } else { What::App }, begins: false })
}
