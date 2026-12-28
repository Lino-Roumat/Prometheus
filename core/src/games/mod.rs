//! Making games with a model. A small model can't write a whole game that works, but it can change one. So a new game
//! begins with a ready one (`ready/`), which works, has pictures and sounds, and holds its numbers and levels on top.
//! The model changes it into what the person wants, plays it to see whether it still works, and does so again for each
//! wish. The games run on the kit in `libraries/game`, which a page gets like any other library.
//!
//! In a chat a game is a creation like any page. In a project's folder it is a page with the kit beside it.

mod play;
pub mod ready;
pub mod share;
mod start;

use crate::agent::Session;
use crate::problem::Result;
use crate::screens::Screens;
use crate::store::{Message, Store};
use crate::tools::Tools;
use regex::Regex;
use std::sync::{Arc, LazyLock};

pub use play::{Played, TryGame};
pub use start::StartGame;

/// What a page loads to be a game of the kit.
pub const KIT: &str = "game-kit.js";
pub const START: &str = "start_game";
pub const TRY: &str = "try_game";
/// The skill that asks for the look and the rules first.
const SKILL: &str = "game";
const FILES: &str = "\nPictures and sounds in the project are used by where they lie: sprite('art/cat.png'), play('art/bark.mp3').";

/// Finds a file that comes with the interface, such as the kit.
pub type Parts = Arc<dyn Fn(&str) -> Option<Vec<u8>> + Send + Sync>;

/// What a chat has to do with games.
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct About {
    /// The person wants one now.
    pub wanted: bool,
    /// One of the kit is there already.
    pub there: bool,
}

/// The person speaks of a game to play. "The game was great, what is the score?" does too, and then the model has one
/// more tool that it doesn't use.
fn speaks_of(words: &str) -> bool {
    static GAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)\b(?:(?:video|mini|computer|browser|arcade|puzzle|platform)?-?games?|jump[ -]?(?:and|&|'?n'?)[ -]?run|platformers?|shoot[ -]?(?:'?em|them)[ -]?up|(?:space|top[ -]?down) shooter|side[ -]?scroller|dungeon crawler|jeux?|minijeux?|jeu de plateformes?|(?:video|mini|computer|hüpf|jump|geschicklichkeits)?spiele?|(?:video)?juegos?|(?:video)?gio(?:co|chi)|jogos?|videojuegos?)\b"
    ).unwrap());
    // what a file or a tool holds is not what the person says
    GAME.is_match(words.split("```").next().unwrap_or(words))
}

/// `history` ends with the question. A game that was linked into the chat counts too.
pub fn about(store: &Store, history: &[Message]) -> Result<About> {
    let question = history.iter().rev().find(|m| m.role == "user" && m.written_by.is_none());
    let mut there = history.iter().any(|m| m.role == "assistant" && m.body.contains(KIT));
    for f in history.iter().filter(|m| m.role == "user").flat_map(|m| &m.files).filter(|f| f.link.is_some()) {
        there = there || store.file(&f.id)?.text.is_some_and(|t| t.contains(KIT));
    }
    Ok(About { wanted: question.is_some_and(|q| speaks_of(&q.body) || q.skill.as_ref().is_some_and(|s| s.name == SKILL)), there })
}

/// Whether a question is about a game, with the chat it is asked in. Its pictures can be used by a model that can't see.
pub fn plays(store: &Store, chat: Option<&str>, words: &str) -> Result<bool> {
    Ok(speaks_of(words) || chat.map(|c| store.messages(c)).transpose()?.is_some_and(|all| all.iter().any(|m| m.role == "assistant" && m.body.contains(KIT))))
}

/// What the person gave of their own, for the guide. The screen puts them into the page, see src/panel/own.ts.
fn own(history: &[Message]) -> String {
    let mut names: Vec<&str> = history.iter().filter(|m| m.role == "user").flat_map(|m| &m.files).filter(|f| f.kind == "image").map(|f| f.name.as_str()).collect();
    names.dedup();
    let Some(last) = names.last() else { return String::new() };
    format!("\nMy own pictures, by their names: {}. One is used like any other: sprite('{last}').", names.join(", "))
}

/// For a chat without a folder.
pub fn in_chat(store: &Arc<Store>, screens: &Arc<Screens<Played>>, tell: &crate::events::Tell, about: About, history: &[Message]) -> Tools {
    if !about.wanted && !about.there {
        return vec![];
    }
    let tries: Tools = vec![Arc::new(TryGame::new(store.clone(), screens.clone(), tell.clone(), about.there, own(history)))];
    // a second one in the same chat only when the person speaks of a game
    let starts: Tools = if about.wanted { vec![Arc::new(StartGame { folder: None, there: about.there, own: own(history) })] } else { vec![] };
    starts.into_iter().chain(tries).collect()
}

/// For a project's folder, which has its own way to try a page.
pub fn in_folder(session: &Arc<Session>, parts: &Parts, about: About) -> Result<Tools> {
    let there = session.folder.root.join(KIT).is_file();
    if !about.wanted && !there {
        return Ok(vec![]);
    }
    Ok(vec![Arc::new(StartGame { folder: Some((session.clone(), parts.clone())), there, own: FILES.into() })])
}

/// The kit as one file, for a game that lies in a folder.
pub fn kit(parts: &Parts) -> Option<String> {
    let read = |name: &str| parts(&format!("libraries/{name}.js")).and_then(|b| String::from_utf8(b).ok());
    Some(format!("{};\n{}", read("game-pictures")?, read("game-kit")?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_words_about_games_bring_the_tools() {
        for q in ["Build me a jump and run", "I want a small video game", "make a space shooter with aliens", "Crée un jeu de plateforme", "Mach mir ein Hüpfspiel", "Bau ein Spiel", "Haz un videojuego", "a platformer please", "Another game, but in pixel art"] {
            assert!(speaks_of(q), "{q}");
        }
        for q in ["Build a gaming news page", "What is a gambit?", "Make the button bigger", "Here:\n```js\nconst game = 1\n```", "Je veux jouer du piano"] {
            assert!(!speaks_of(q), "{q}");
        }
    }
}
