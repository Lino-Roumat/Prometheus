//! A question that begins with a command, such as "/grill-me my plan".

use super::read::command;
use super::{fits, tongue};
use crate::models::{Model, Place};
use crate::problem::{Problem, Result};
use crate::store::{Needs, Origin, Project, Skill, SkillUse};
use crate::App;
use regex::Regex;
use std::sync::LazyLock;

/// The most of a model's memory that one skill may fill.
const MOST: u64 = 2;

/// The command and the words behind it. None when the text begins with something else.
pub fn split(text: &str) -> Option<(String, &str)> {
    let rest = text.trim_start().strip_prefix('/')?;
    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let (name, words) = rest.split_at(end);
    // a pack writes its name in front, as in /superpowers:brainstorming
    let own = name.rsplit(':').next().unwrap_or(name);
    // "/etc/hosts" and "/s" are no commands
    let is_name = !own.is_empty() && own.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') && name.chars().all(|c| c != '/');
    is_name.then(|| (command(own), words.trim()))
}

/// It asks in plain words for a new game, of a kind that the skill for games can make. A model on this PC that had to
/// find the skill by itself looked at three other things first, and then wrote a game without the kit that never ended.
fn new_game(text: &str) -> bool {
    static ASKS: LazyLock<Regex> = LazyLock::new(|| {
        let make = "make|create|build|code|program|write|develop|design|begin|start|fais|faire|crée|créer|creer|construis|erstell\\w*|bau\\w*|mach\\w*|programmier\\w*|crea\\w*|haz";
        let one = "a|an|my|another|une?|mon|ein(?:e|en)?|mein(?:e|en)?|una?|mi|il mio";
        Regex::new(&format!(r"(?i)\b(?:{make})[\s-]+(?:(?:me|us|moi|nous|mir|uns)\s+)?(?:{one})\s+[^.?!\n]{{0,60}}?\b(?:game|jeu|juego|gioco|\w*spiel|platformer|dungeon crawler|rogue-?\s?lite|rogue-?\s?like)\b")).unwrap()
    });
    /// Kinds the kit doesn't fit, and things that only belong to a game.
    static OTHER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:3d|cards?|quiz|trivia|chess|checkers|tic|memory|words?|hangman|sudoku|board|racing|race|snake|tetris|pong|typing|text|math|review|list|summary|essay|article|rules|logo|website|poster|python|unity|godot|unreal|game (?:plan|over|night|pad|show|idea|design|name|title|engine|store|site)s?|about games?)\b").unwrap());
    ASKS.is_match(text) && !OTHER.is_match(text)
}

/// The words of a skill that this model gets. Those on this PC read slowly and forget quickly.
pub fn words_for(s: &Skill, model: &Model) -> String {
    s.short.clone().filter(|_| model.place == Place::Local).unwrap_or_else(|| s.words.clone())
}

/// The files a model hears of when it reads these words of a skill. A short form names the few it needs, and more would
/// only lead a small model away from what was asked.
pub fn files_for(s: &Skill, words: &str) -> Vec<String> {
    let short = s.short.as_deref() == Some(words);
    let named = |f: &str| words.contains(f.rsplit('/').next().unwrap_or(f));
    s.files.iter().filter(|f| !f.to_uppercase().contains("LICENSE") && (!short || named(f))).cloned().collect()
}

/// What the model reads for a question that was asked with a skill, without the rest of the question.
pub fn told(used: &SkillUse, files: &[String], asked: &str, here: &tongue::Here) -> String {
    tongue::block(&used.name, &tongue::put(&used.name, &used.words, files, Some(asked), here))
}

/// The question without its command.
pub fn rest<'a>(body: &'a str, used: Option<&SkillUse>) -> &'a str {
    match split(body) {
        Some((name, rest)) if used.is_some_and(|u| u.name == name) => rest,
        _ => body,
    }
}

impl App {
    /// The skill a question names, if there is one and it can be used here. Refused before anything is saved, so the
    /// person's text stays in the message box. `draft` is a skill that is only being tried.
    pub(crate) fn skill_for(&self, text: &str, model: &Model, project: Option<&Project>, draft: Option<&str>) -> Result<Option<SkillUse>> {
        let Some((name, _)) = split(text) else {
            let game = model.place == Place::Local && new_game(text);
            return Ok(if game { self.skill_for("/make-a-game", model, project, None).ok().flatten() } else { None });
        };
        if let Some(used) = draft.map(|step| self.draft_use(step)).transpose()?.filter(|d| d.name == name) {
            return if used.stays && model.place == Place::Cloud { Err(Problem::new("skill_try_here").app(&name)) } else { Ok(Some(used)) };
        }
        let Some(s) = self.store.skill_named(&name)? else { return Ok(None) };
        let no = |code: &str| Err(Problem::new(code).app(&s.name));
        if !s.on {
            return no("skill_off");
        }
        if s.stays && model.place == Place::Cloud {
            return no("skill_stays");
        }
        if s.origin == Origin::Ready && s.needs != Needs::Nothing && !model.tools {
            return no("skill_needs_tools");
        }
        let folder = project.is_some_and(|p| p.folder.is_some());
        // of the others we only guess what they need, so the model is told what is missing
        if s.origin == Origin::Ready && !fits(s.needs, folder, folder && self.agent.runs()) {
            return no(if folder { "skill_needs_programs" } else { "skill_needs_folder" });
        }
        let words = words_for(&s, model);
        if model.memory.is_some_and(|m| crate::chat::tokens(&words) > m / MOST) {
            return no("skill_too_long");
        }
        Ok(Some(SkillUse { name: s.name, words, stays: s.stays }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_command_is_a_command() {
        assert_eq!(split("/grill-me my plan\nfor May"), Some(("grill-me".into(), "my plan\nfor May")));
        assert_eq!(split(" /Superpowers:Brainstorming "), Some(("brainstorming".into(), "")));
        for no in ["grill-me", "/etc/hosts is a file", "/ hello", "/", "a /b", "/what?", "//x"] {
            assert_eq!(split(no), None, "{no}");
        }
    }

    #[test]
    fn plain_words_for_a_new_game_begin_one() {
        for yes in ["Make me a dungeon game with skeletons.", "can you create a small game where a frog eats flies?", "Build a platformer", "I want to make a rogue lite dungeon crawler rpg game", "Fais-moi un jeu avec un chevalier", "Crée un petit jeu", "Mach mir ein Spiel", "Erstelle ein Jump-and-Run-Spiel"] {
            assert!(new_game(yes), "{yes}");
        }
        for no in ["Make the game faster", "Make the hero a wizard", "Make a game plan for May", "Make a card game", "make me a quiz game", "Write a review of my favourite game", "What is a good game?", "Create a snake game in Python", "Make a logo", "hi"] {
            assert!(!new_game(no), "{no}");
        }
    }
}
