//! The skills that questions of a chat were asked with, as the model reads them.

use super::command::{files_for, rest, told};
use super::games;
use super::tongue::Here;
use super::tool::left_out;
use crate::models::{Model, Place};
use crate::problem::Result;
use crate::store::{Message, Store};
use crate::tools::Tools;
use std::collections::HashMap;

/// What a question says when it is only a command.
const BEGIN: &str = "Begin.";
/// Stands between a skill and what the person wrote.
const WANTED: &str = "Here is what I want:\n";

/// A chat that was told how to make a game, by the person or because the model looked it up.
pub fn makes_a_game(history: &[Message]) -> bool {
    history.iter().any(|m| m.skill.as_ref().is_some_and(|s| s.name == games::NAME) || m.steps.iter().any(|s| s.tool == super::USE && s.shown["skill"] == games::NAME))
}

/// It was told how the kit for games is used, so it needs no other way to pictures and sounds.
pub fn knows_the_kit(history: &[Message]) -> bool {
    makes_a_game(history) && !history.iter().any(|m| m.skill.as_ref().is_some_and(|s| s.name == games::NAME && !games::has_kit(&s.words)))
}

#[derive(Default)]
pub struct Taught {
    /// For each question with a skill: the words of the skill, and what the person wrote themselves.
    by: HashMap<String, (String, String)>,
    /// With little memory they stand in the instructions, which always stay, and not in front of the question.
    apart: bool,
    /// The newest is the one that counts.
    last: Option<(String, String)>,
}

impl Taught {
    pub fn read(store: &Store, history: &[Message], answer: &Message, model: &Model, tools: &Tools) -> Result<Taught> {
        let mut out = Taught::default();
        if history.iter().all(|m| m.skill.is_none()) {
            return Ok(out);
        }
        let on: Vec<String> = store.skills()?.into_iter().filter(|s| s.on).map(|s| s.name).collect();
        let names: Vec<&str> = tools.iter().map(|t| t.spec().name).collect();
        let here = Here { tools: &names, skills: &on };
        let mut said: Vec<(&str, &str)> = vec![];
        for (n, m) in history.iter().enumerate() {
            let Some(used) = &m.skill else { continue };
            let own = Some(rest(&m.body, Some(used))).filter(|r| !r.is_empty()).unwrap_or(BEGIN).to_string();
            let mut words = String::new();
            // one that must stay on this PC is not told to a service online, and one the person left out to nobody
            if !(used.stays && model.place == Place::Cloud) && !left_out(history, answer, &used.name, n) {
                words = if said.contains(&(&used.name, &used.words)) {
                    format!("[Follow the instructions \"{}\" above again.]\n\n", used.name)
                } else {
                    let files = store.skill_named(&used.name)?.map(|s| files_for(&s, &used.words)).unwrap_or_default();
                    told(used, &files, rest(&m.body, Some(used)), &here)
                };
                if !said.contains(&(&used.name, &used.words)) {
                    out.last = Some((used.name.clone(), words.clone()));
                }
                said.push((&used.name, &used.words));
            }
            out.by.insert(m.id.clone(), (words, own));
        }
        Ok(out)
    }

    pub fn is_empty(&self) -> bool {
        self.last.is_none()
    }

    /// From now on the newest skill stands in the instructions. Returns what to add there.
    pub fn move_apart(&mut self) -> String {
        self.apart = true;
        self.last.as_ref().map_or(String::new(), |(_, words)| format!("\n\n{}", words.trim_end()))
    }

    /// The words of a question. None for one without a skill.
    pub fn question(&self, id: &str) -> Option<String> {
        let (words, own) = self.by.get(id)?;
        let words = match &self.last {
            Some((name, _)) if self.apart && !words.is_empty() => format!("[Follow the instructions \"{name}\" that were given to you.]\n\n"),
            _ => words.clone(),
        };
        Some(if words.is_empty() { own.clone() } else { format!("{words}{WANTED}{own}") })
    }
}
