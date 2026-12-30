//! Small, source-backed decisions for questions with little word overlap. Build on demand
//! from the project's text index. No second copy of a conversation or background model.
use super::telling::split;
use crate::chat::looks_secret;
use crate::problem::Result;
use crate::store::{Message, Scope, Spot, Store};
use regex::Regex;
use std::collections::HashSet;
use std::ops::Range;
use std::sync::LazyLock;

const CAST: &str = r"character* OR hero* OR player* OR avatar* OR joueur* OR personnage* OR héros OR héroïne*";
// Explicit labels like "Game Forest:" or "Pour le jeu Lune:" are scope, not corrections.
static GAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(
    r"(?i)^\s*(?:(?:for (?:the )?|pour (?:le )?)?(?:game|jeu)\s+)([\pL\d _-]{1,48})\s*:"
).unwrap());
static NAMED: LazyLock<Regex> = LazyLock::new(|| Regex::new(
    r"(?i)\b(?:character|hero|player|avatar|joueur|personnage|héros|héroïne)\s+([\pL\d_-]+)\b"
).unwrap());
static COLOUR: LazyLock<Regex> = LazyLock::new(|| Regex::new(concat!(
    r"(?i)\b(?:character|hero|player|avatar|joueur|personnage|héros|héroïne)\s+([\pL\d_-]+)\s*",
    r"(?:(?:is|will be|should be|wears|uses|turns|must be|reste|porte|est|sera|devient|doit être|:|=)\s*)?",
    r"(?:now |actually |maintenant |désormais |finalement )?",
    r"(?:(?:dark|light|bright|deep|pale) )?",
    r"(?:red|blue|green|purple|violet|yellow|orange|black|white|grey|gray|pink|gold|silver|teal|brown|cyan|magenta|turquoise|crimson|indigo|navy|lavender|lilac|amber|scarlet|maroon|coral|lime|beige|aqua|mint|burgundy|sapphire|emerald|peach|plum|olive|lilas|ambre|écarlate|bordeaux|",
    r"rouge|bleue?|verte?|violette|jaune|noire?|blanc|blanche|grise?|rose|dorée?|argentée?|marron)\b"
)).unwrap());

fn request(text: &str) -> bool {
    if text.len() > 1500 || text.contains('`') {
        return false;
    }
    let words = split(text);
    let has = |set: &[&str]| words.iter().any(|(_, w)| set.contains(&w.as_str()));
    has(&["avatar", "avatars", "player", "players", "joueur", "joueurs", "character", "characters", "hero", "heroes", "heroine", "heroines", "personnage", "personnages", "heros"])
        && has(&["color", "colors", "colour", "colours", "hue", "hues", "tint", "tints", "coloured", "colored", "shade", "shades", "palette", "couleur", "couleurs", "teinte", "teintes"])
        && !has(&["background", "backdrop", "logo", "menu", "font", "fond", "police", "eyes", "yeux", "hair", "cheveux"])
}

/// Keep exact byte ranges. A question, a quotation or a hypothetical is not a decision.
fn choices(text: &str) -> Vec<(String, Range<usize>)> {
    if text.len() > 16384 || text.contains(['`', '"', '“', '«']) || looks_secret(text) {
        return vec![];
    }
    let mut out = vec![];
    let mut offset = 0;
    for sentence in text.split_inclusive(['.', '!', '?', '\n', ';']) {
        let start = offset;
        offset += sentence.len();
        if sentence.ends_with('?') || sentence.trim_start().starts_with('>') || sentence.len() > 640 {
            continue;
        }
        for c in COLOUR.captures_iter(sentence) {
            let at = c.get(0).unwrap().range();
            let prefix = sentence[..at.start].trim().to_lowercase();
            if !matches!(prefix.as_str(), "" | "for the game:" | "pour le jeu :" | "correction:" | "correction :" | "actually," | "actually" | "now" | "make" | "finalement," | "le" | "la")
                && ![" and", " et", ",", ":", " and le", " et le"].iter().any(|end| prefix.ends_with(end)) {
                continue;
            }
            if split(&prefix).iter().any(|(_, w)| matches!(w.as_str(), "if" | "maybe" | "si" | "example" | "exemple" | "suppose" | "not" | "forget" | "oublie")) {
                continue;
            }
            let tail = sentence[at.end..].trim_start().to_lowercase();
            if !tail.is_empty() && !tail.starts_with(['.', ',', '!']) && !["and ", "et ", "instead", "now", "not ", "rather than "].iter().any(|s| tail.starts_with(s)) {
                continue;
            }
            out.push((c[1].to_lowercase(), start + at.start..start + at.end));
        }
    }
    out
}

/// None means ordinary lexical search. An empty selection means the question is covered
/// but no matching decision can be shared. Do not fill the gap with a model's guesses.
pub(super) fn select(store: &Store, scope: &Scope, history: &[Message], given: &[&Spot], limit: usize) -> Result<Option<Vec<Spot>>> {
    let Some((question, earlier)) = history.split_last().filter(|(q, _)| request(&q.body)) else { return Ok(None) };
    let names: HashSet<_> = NAMED.captures_iter(&question.body).map(|c| c[1].to_lowercase())
        .filter(|s| !matches!(s.as_str(), "is" | "and" | "est" | "et" | "color" | "colour" | "palette")).collect();
    let mut seen = HashSet::new();
    let mut out = vec![];
    let own: Vec<_> = earlier.iter().filter(|m| m.is_from_person()).rev().take(32)
        .flat_map(|m| choices(&m.body).into_iter().map(move |(key, _)| (key, m.created_at))).collect();
    let candidates: Vec<_> = store.statements(scope, CAST)?.into_iter().filter_map(|said| {
        let facts = choices(&said.body);
        if !facts.iter().any(|(key, _)| names.is_empty() || names.contains(key)) {
            return None;
        }
        let game = GAME.captures(&said.body).map(|c| (c[1].trim().to_lowercase(), c.get(0).unwrap().end()));
        Some((said.message, said.body, said.at, facts, game))
    }).collect();
    let mut labels = HashSet::new();
    let mut games = Vec::new();
    for (id, _, _, _, game) in &candidates {
        if let Some((name, end)) = game.as_ref().filter(|(name, _)| labels.insert(name.clone())) {
            games.push((name.clone(), Spot { message: id.clone(), from: 0, to: *end }));
        }
    }
    let asked = format!(" {} ", split(&question.body).into_iter().map(|(_, w)| w).collect::<Vec<_>>().join(" "));
    let matches: Vec<_> = games.iter().filter(|(name, _)| {
        let label = split(name).into_iter().map(|(_, w)| w).collect::<Vec<_>>().join(" ");
        asked.contains(&format!(" {label} "))
    }).collect();
    if games.len() > 1 && matches.len() != 1 {
        // Only the labels go to the model, so it can ask which game without mixing facts.
        return Ok(Some(games.iter().take(limit).map(|(_, spot)| spot.clone()).collect()));
    }
    // A named game can have been archived while a different one is still visible.
    if matches.is_empty() && !games.is_empty() && Regex::new(r"(?i)\b(?:in|for|dans|pour)\s+(?:(?:the|le)\s+)?(?:game|jeu)\s+[\pL\d]").unwrap().is_match(&question.body) {
        return Ok(Some(vec![]));
    }
    let selected = matches.first().map(|(name, _)| name.clone());
    for (message, body, created, mut facts, game) in candidates {
        if selected.as_ref().is_some_and(|wanted| game.as_ref().is_none_or(|(name, _)| name != wanted)) {
            continue;
        }
        let all = facts.len();
        facts.reverse();
        facts.retain(|(key, at)| {
            (names.is_empty() || names.contains(key)) && seen.insert(key.clone())
                && !own.iter().any(|(name, time)| name == key && *time >= created)
                && !given.iter().any(|s| s.message == message && s.from < at.end && at.start < s.to)
        });
        // Keep a short, uninterrupted list together. When one choice changes only
        // the surviving clauses of the old message are allowed back in.
        if facts.len() == all && all > 0 {
            let first = facts[all - 1].1.start;
            let last = facts[0].1.end;
            let stops = ['.', '!', '?', '\n', ';'];
            let start = body[..first].rfind(stops).map_or(0, |i| i + 1);
            let end = body[last..].find(stops).map_or(body.len(), |i| last + i + 1);
            if end - start <= 320 {
                let mut rest = body[start..end].to_string();
                for (_, range) in &facts {
                    rest.replace_range(range.start - start..range.end - start, "");
                }
                let joins = ["for", "the", "game", "and", "pour", "le", "jeu", "et", "la", "make", "instead", "correction", "actually", "now"];
                if split(&rest).iter().all(|(_, w)| joins.contains(&w.as_str())) {
                    facts.truncate(1);
                    facts[0].1 = start..end;
                }
            }
        }
        for (_, at) in facts {
            out.push(Spot { message: message.clone(), from: at.start, to: at.end });
            if out.len() == limit {
                return Ok(Some(out));
            }
        }
    }
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_assertions_count() {
        for text in ["Is Character A blue?", "Maybe Character A is red.", "If Character A is blue, try again.", "Character A is not blue.", "Character A is blue or red.", "Character A is blue today?", "A quote: « Character A is blue »"] {
            assert!(choices(text).is_empty(), "{text}");
        }
        let text = "Le personnage Étoile sera rouge.";
        assert_eq!(&text[choices(text)[0].1.clone()], "personnage Étoile sera rouge");
        assert!(!request("What color is the menu behind the characters?"));
    }
}
