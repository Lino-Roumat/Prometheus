//! Someone asks in plain words for a new game. A small, simple one is made with the kit, because a small model that had to
//! find the skill by itself looked at three other things first, and then wrote a game that never ended. The kit only knows
//! running, jumping and boxes: with it, a request for a rogue-lite with upgrades came back without attacks and upgrades
//! from a model that wrote a whole dungeon crawler without it.

use crate::models::Model;
use regex::Regex;
use std::sync::LazyLock;

pub const NAME: &str = "make-a-game";

/// What the model reads instead of the kit when the kit can't do what was asked. Every sentence is here because a real
/// game went wrong without it, see `trial/builds`.
pub const OWN: &str = include_str!("own-game.md");

/// The same where the model writes files, in a folder that Prometheus made or in that of a project.
pub static IN_A_FOLDER: LazyLock<String> = LazyLock::new(|| {
    let words = OWN.replace("\r\n", "\n");
    let words = words.replace("as one ```html page that needs nothing from the internet. The mark ```html stands on a line of its own. Ask nothing.", "into index.html. It needs nothing from the internet. Ask nothing.");
    let words = words.replace("Write only the lines that change, between SEARCH and REPLACE.", "Look at the file first, then change only the lines it takes.");
    words.replace("\n\nIn a project with a folder write it to index.html.", "")
});

/// These words of the skill, from this version or an earlier one, tell of the kit.
pub fn has_kit(words: &str) -> bool {
    words.contains("makeGame(")
}

/// It asks for a new game of any kind.
pub fn wanted(text: &str) -> bool {
    static ASKS: LazyLock<Regex> = LazyLock::new(|| {
        let make = "make|create|build|code|program|write|develop|design|begin|start|fais|faire|crée|créer|creer|construis|erstell\\w*|bau\\w*|mach\\w*|programmier\\w*|crea\\w*|haz";
        let one = "a|an|my|another|une?|mon|ein(?:e|en)?|mein(?:e|en)?|una?|mi|il mio";
        let game = r"game|jeu|juego|gioco|\w*spiel|platformer|dungeon crawler|rogue-?\s?lite|rogue-?\s?like|rpg|deck-?\s?builder|tower defen[cs]e";
        Regex::new(&format!(r"(?i)\b(?:{make})[\s-]+(?:(?:me|us|moi|nous|mir|uns)\s+)?(?:{one})\s+[^.?!\n]{{0,60}}?\b(?:{game})\b")).unwrap()
    });
    /// Things that only belong to a game, and a quiz, which has cards of its own in the chat.
    static OTHER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:quiz|trivia|review|list|story|poem|song|texts? (?:about|for)|summary|essay|article|rules|logo|website|poster|python|unity|godot|unreal|game (?:plan|over|night|pad|show|idea|design|name|title|engine|store|site)s?|about games?)\b").unwrap());
    // what a longer request says further down is about the game
    let first = text.trim().lines().next().unwrap_or("");
    ASKS.is_match(text) && !OTHER.is_match(first)
}

/// The kit can do all of what was asked, or the model is too small to do without.
pub fn fits_the_kit(text: &str, model: &Model) -> bool {
    /// Kinds of games and parts of them that the kit doesn't have.
    static MORE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:3d|cards?|cartes|karten\w*|deck\w*|chess|checkers|tic|memory|words?|hangman|sudoku|board|racing|race|snake|tetris|pong|typing|text|math|rogue\S*|rpg|crawler|role-?playing|turns?|turn-based|rundenbasiert\w*|upgrades?|améliorations?|shops?|boutique|inventory|inventaire|inventar|quests?|quêtes?|battles?|combat|fight\w*|attacks?|weapons?|armes?|waffen|spells?|craft\w*|tower|strategy|stratégie|strategie\w*|simulat\w*|tycoon|idle|clicker|multiplayer|players|level up|companions?|random\w*|procedural\w*|bosse?s?)\b").unwrap());
    /// A list of wishes, one on each line.
    static LIST: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\s*(?:\d+[.)]|[-*•])\s+\S").unwrap());
    const SHORT: usize = 40;
    is_tiny(model) || !(MORE.is_match(text) || LIST.is_match(text) || text.split_whitespace().count() > SHORT)
}

/// Its name says that it is a small one. We tried 4B and 12B: neither writes a whole game without mistakes.
pub fn is_tiny(model: &Model) -> bool {
    static SIZE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:^|[^a-z0-9.])(\d+(?:\.\d+)?)b(?:[^a-z0-9]|$)").unwrap());
    const BILLIONS: f64 = 13.0;
    [&model.id, &model.name].into_iter().find_map(|n| SIZE.captures(n)).and_then(|c| c[1].parse::<f64>().ok()).is_some_and(|b| b < BILLIONS)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(id: &str) -> Model {
        serde_json::from_value(serde_json::json!({ "key": id, "id": id, "name": id, "source": "strata", "sourceName": "Strata", "place": "local", "vision": false, "efforts": [], "memory": null, "loaded": true })).unwrap()
    }

    #[test]
    fn plain_words_for_a_new_game_begin_one() {
        for yes in ["Make me a dungeon game with skeletons.", "can you create a small game where a frog eats flies?", "Build a platformer", "I want to make a rogue lite dungeon crawler rpg game", "Fais-moi un jeu avec un chevalier", "Crée un petit jeu", "Mach mir ein Spiel", "Erstelle ein Jump-and-Run-Spiel", "Make a card game", "Make me a small RPG in the browser. It needs:\n1. a quest with a list of steps"] {
            assert!(wanted(yes), "{yes}");
        }
        for no in ["Make the game faster", "Make the hero a wizard", "Make a game plan for May", "make me a quiz game", "Write a review of my favourite game", "Write a text about a game I like", "What is a good game?", "Create a snake game in Python", "Make a logo", "Make me a budget app in the browser", "hi"] {
            assert!(!wanted(no), "{no}");
        }
    }

    #[test]
    fn the_kit_only_comes_when_it_can_do_all_of_it() {
        let large = [model("qwen4-35b-a3b"), model("Mistral 5 Nano NemoChunk")];
        for m in &large {
            for yes in ["Make me a dungeon game with skeletons.", "Build a platformer", "Crée un petit jeu", "make a game where I push boxes"] {
                assert!(fits_the_kit(yes, m), "{yes}");
            }
            for no in ["Make a card game", "Make me an action rogue-lite in the browser, seen from above.", "Make a turn-based dungeon crawler", "Make a small game with a shop", "Make a game. It needs:\n1. a frog\n2. flies", "Mach mir ein Kartenspiel"] {
                assert!(!fits_the_kit(no, m), "{no}");
            }
        }
        for small in ["qwen3.5:4b", "gemma-4-12b-it", "Llama 3.2 1.5B"] {
            assert!(fits_the_kit("Make a rogue-lite with upgrades", &model(small)), "{small}");
        }
    }

    #[test]
    fn the_words_for_an_own_game_are_short_and_have_no_kit() {
        assert!(!has_kit(OWN) && OWN.len() < 2500, "{}", OWN.len());
        assert!(IN_A_FOLDER.contains("into index.html") && !["```", "SEARCH", "a project with"].iter().any(|w| IN_A_FOLDER.contains(w)), "{}", *IN_A_FOLDER);
        let ready = super::super::ready::all().iter().find(|r| r.entry.name == NAME).unwrap();
        assert!(has_kit(&ready.skill.read.words) && has_kit(ready.short.as_deref().unwrap()));
    }
}
