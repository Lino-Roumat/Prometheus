//! Folder names only.

use regex::Regex;
use std::sync::LazyLock;

const MAKE: &str = r"make|create|build|code|program|write|develop|design|begin|start|want|need|fais|faire|crée|créer|creer|construis|développe|veux|voudrais|erstell\w*|bau\w*|mach\w*|programmier\w*|entwick\w*|will|möchte|crea\w*|haz|hazme|construye|quiero|fammi|costruisci|voglio|faz|faça|quero";
const ONE: &str = "a|an|my|another|me an?|us an?|une?|mon|ma|moi une?|ein(?:e|en)?|mein(?:e|en)?|mir ein(?:e|en)?|una?|mi|um|uma|il mio|la mia";
const APP: &str = r"apps?|application|applis?|web ?app|web ?site|web ?page|landing page|home ?page|dashboard|tracker|calculator|planner|organi[sz]er|timer|stopwatch|to-?do list|drawing tool|paint tool|site(?: web| internet)?|page web|calculatrice|minuteur|tableau de bord|anwendung|webseite|rechner|haushaltsbuch|aplicación|página web|calculadora|applicazione|sito(?: web)?|calcolatrice|aplicativo|aplicação";
const GAME: &str = r"game|jeu|juego|gioco|jogo|\w*spiel|platformer|dungeon crawler|rogue-?\s?lite|rogue-?\s?like|rpg|deck-?\s?builder|tower defen[cs]e";
/// The longest name of a folder, in letters.
const LONGEST: usize = 40;
/// Names Windows keeps for devices.
const DEVICES: [&str; 6] = ["con", "prn", "aux", "nul", "com", "lpt"];

/// The name of its folder, from what was asked: "Make me a card game with dragons" is "Card game".
pub fn name(text: &str) -> String {
    static WHAT: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"(?i)\b(?:{MAKE})[\s-]+(?:(?:me|us|moi|nous|mir|uns)\s+)?(?:{ONE})\s+([^.,:;?!\n]{{0,60}}?\b(?:{GAME}|{APP})\b)([^.,:;?!\n]{{0,60}})")).unwrap());
    let found = WHAT.captures(text).map(|c| {
        let what = c[1].to_string();
        // "a game where a frog eats flies" is more than "Game"
        if what.split_whitespace().count() > 1 { what } else { format!("{what}{}", &c[2]) }
    });
    tidy(&found.unwrap_or_default())
}

/// A name that every Windows takes for a folder.
pub fn tidy(name: &str) -> String {
    let plain: String = name.chars().map(|c| if c.is_alphanumeric() || matches!(c, '-' | '\'' | '’') { c } else { ' ' }).collect();
    let mut out = String::new();
    for word in plain.split_whitespace() {
        if out.chars().count() + word.chars().count() + 1 > LONGEST {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    let device = |n: &str| DEVICES.iter().any(|d| n.trim_end_matches(|c: char| c.is_ascii_digit()) == *d);
    if out.is_empty() || device(&out.to_lowercase()) {
        return "My build".into();
    }
    let first = out.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    format!("{first}{}", out.chars().skip(1).collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_is_called_like_what_was_asked_for() {
        for (asked, called) in [
            ("Make me a turn-based dungeon crawler in the browser.", "Turn-based dungeon crawler"), ("Build me a budget app: it needs a list", "Budget app"), ("make a game where a frog eats flies", "Game where a frog eats flies"),
            ("Crée un petit jeu", "Petit jeu"), ("Make me a \"Star / Fox\" game", "Star Fox game"), ("something else", "My build"), ("Make an app", "App"),
        ] {
            assert_eq!(name(asked), called, "{asked}");
        }
        for (said, called) in [("con", "My build"), ("COM1", "My build"), ("../../etc", "Etc"), ("a:b*c?.", "A b c"), ("", "My build"), ("Common ground", "Common ground")] {
            assert_eq!(tidy(said), called);
        }
        assert!(tidy(&"very ".repeat(30)).chars().count() <= LONGEST);
    }
}
