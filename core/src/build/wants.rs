//! Who asks for a new game or app, in plain words of any of the usual languages, and what its folder is called.

use crate::skills;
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

/// It asks for a new app: something with a page that people use.
fn app(text: &str) -> bool {
    static ASKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"(?i)\b(?:{MAKE})[\s-]+(?:{ONE})\s+[^.?!\n]{{0,60}}?\b(?:{APP})\b")).unwrap());
    // words about one, or something a page can't be
    static OTHER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:review|story|poem|song|(?:texts?|copy|words|content|ideas?|names?|prompt|plan|specs?|brief|pitch|slogan|description|article|essay|summary|report|email|post|letter|quiz|list|logo|icon|picture|image|diagram|flowchart|mockup|presentation|slides|spreadsheet|table|script|function|query|regex|skill|thread) (?:of|for|about|to|that|on|with|in)|python|java|kotlin|swift|flutter|react native|rust|c\+\+|c#|django|flask|electron|discord|telegram|android|ios|excel|unity|(?:app|website|site|page) (?:idea|name|plan|store|logo|review|icon)s?)\b").unwrap());
    let first = text.trim().lines().next().unwrap_or("");
    ASKS.is_match(text) && !OTHER.is_match(first)
}

/// It asks for a new game or app.
pub fn is_new(text: &str) -> bool {
    /// How to make one is no wish for one.
    static WHO_ASKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\W*(?:how (?:do|does|did|would|can|should|to|hard|long)|what|why|which|where|when|who|is|are|does|did|comment|pourquoi|combien|quel\w*|wie|warum|wieso|was|welche\w*|cómo|qué|cuál\w*|come|perché|quale)\b").unwrap());
    !WHO_ASKS.is_match(text) && (skills::wants_a_game(text) || app(text))
}

/// It asks for work on what is there, and is no plain question or a word of thanks.
pub fn changes(text: &str) -> bool {
    static CHAT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\W*(?:hi|hey|hello|bonjour|salut|hallo|hola|ciao|ok(?:ay)?|yes|no|oui|non|ja|nein|thanks?(?: you)?(?: so much| a lot)?|merci(?: beaucoup)?|danke(?: dir)?|gracias|grazie|great|perfect|parfait|perfekt|super|cool|nice|good job|well done|(?:i|we) (?:really )?(?:love|like) (?:it|this)|(?:that|it)(?:'s| is) (?:good|great|perfect|nice|fine))\W*$").unwrap());
    static ASKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\W*(?:what|why|how|who|when|where|which|is|are|was|does|did|do|explain|tell me|describe|qu(?:e|oi|i|el\w*|and)|qu'|c'est quoi|est-ce|pourquoi|comment|combien|où|explique|was|warum|wieso|wie|wer|wann|wo|welche\w*|erklär\w*|qué|cómo|por qué|quién|cuándo|dónde|che|come|perché)\b").unwrap());
    static WORK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:can|could|would|will) (?:you|we|it)\b|\bwhat about\b|\bhow about\b|\b(?:peux|pourrais|peut)[- ](?:tu|on)\b|\bkannst du\b|\bkönntest du\b|\bpuedes\b|\bpuoi\b|\b(?:add|change|fix|repair|remove|replace|ajoute|corrige|répare|enlève|ändere|repariere)\b").unwrap());
    static KNOWS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:can|could|would) you (?:please )?(?:explain|tell|describe|say)\b").unwrap());
    let text = text.trim();
    if text.is_empty() || CHAT.is_match(text) {
        return false;
    }
    let question = ASKS.is_match(text) || (text.ends_with('?') && !text.contains('\n'));
    !question || (WORK.is_match(text) && !KNOWS.is_match(text))
}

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
    fn plain_words_for_a_new_app_or_game_begin_one() {
        for yes in [
            "Make me a budget app in the browser. It needs:\n1. a list of what I spent", "Build a small website for my bakery", "can you create a habit tracker?", "I want an app that reminds me to water my plants", "I need a calculator for tips",
            "Fais-moi une application pour mes recettes", "Crée un site web pour mon club", "Mach mir eine App für meine Einkäufe", "Hazme una aplicación de notas", "Make me a turn-based dungeon crawler", "Crée un petit jeu", "Create a pomodoro timer",
        ] {
            assert!(is_new(yes), "{yes}");
        }
        for no in [
            "Make the app faster", "What is a good budget app?", "Write a text for my website", "Give me ideas for an app", "Write a review of an app", "Create a Python script that renames files", "Make a list of apps I could try", "Write a poem", "hi",
            "How do I make an app?", "Make a plan for my app", "Write a function for my website", "Create an Android app in Kotlin", "Build me a discord app", "Translate this page", "Make a table of the calculators you know", "Explain what a website is",
        ] {
            assert!(!is_new(no), "{no}");
        }
    }

    #[test]
    fn work_on_a_build_is_told_from_talk_about_it() {
        for yes in ["Make the hero faster", "The potion does nothing", "Can you add a shop?", "Use sprite B for the rogue", "Ajoute un bouton", "How about a boss at the end?", "the sword is broken, why? fix it", "Yes, with dragons", "Bigger cards please"] {
            assert!(changes(yes), "{yes}");
        }
        for no in ["What does the potion do?", "Thanks!", "ok", "How do I play it?", "I love it", "Why is it slow?", "Can you explain the rules?", "Merci beaucoup", "Is it finished?", ""] {
            assert!(!changes(no), "{no}");
        }
    }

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
