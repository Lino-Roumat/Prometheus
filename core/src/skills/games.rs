//! Recognise a game request and give advice for the available format.

use crate::models::Model;
use regex::Regex;
use std::sync::LazyLock;

pub const OWN: &str = include_str!("own-game.md");

/// The same where the model writes files, in a folder that Prometheus made or in that of a project.
pub static IN_A_FOLDER: LazyLock<String> = LazyLock::new(|| {
    let words = OWN.replace("\r\n", "\n");
    let words = words.replace("as one ```html page that needs nothing from the internet. The mark ```html stands on a line of its own. Ask nothing.", "into index.html. It needs nothing from the internet. Ask nothing.");
    let words = words.replace("Write only the lines that change, between SEARCH and REPLACE.", "Look at the file first, then change only the lines it takes.");
    words.replace("\n\nIn a project with a folder write it to index.html.", "")
});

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

/// Its name says that it is a small one. We tried 4B and 12B: neither writes a whole game without mistakes.
pub fn is_tiny(model: &Model) -> bool {
    static SIZE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:^|[^a-z0-9.])(\d+(?:\.\d+)?)b(?:[^a-z0-9]|$)").unwrap());
    const BILLIONS: f64 = 13.0;
    [&model.id, &model.name].into_iter().find_map(|n| SIZE.captures(n)).and_then(|c| c[1].parse::<f64>().ok()).is_some_and(|b| b < BILLIONS)
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn the_guide_is_short_and_matches_the_destination() {
        assert!(!OWN.contains("makeGame(") && OWN.len() < 2500, "{}", OWN.len());
        assert!(IN_A_FOLDER.contains("into index.html") && !["```", "SEARCH", "a project with"].iter().any(|w| IN_A_FOLDER.contains(w)), "{}", *IN_A_FOLDER);
    }
}
