//! The person's skills, for a model that is asked about them: what is there, a new one, and switching one on or off.
//! Deleting is in `remove.rs`, like everything that is deleted.

use super::back::Back;
use super::settings::on;
use super::{broke, with, Did, Inside};
use crate::skills::{card, command_for, Card};
use crate::store::{Origin, Skill, SkillChange};
use serde_json::{json, Value};

const SEEN: &str = "The person sees the skill now, with buttons to save it, to try it or to leave it. It is not saved yet, and that is up to them.";

/// The parts of a skill that `like` holds.
pub fn skill_as(s: &Skill, like: &SkillChange) -> SkillChange {
    SkillChange { on: like.on.map(|_| s.on), alone: like.alone.map(|_| s.alone), stays: like.stays.map(|_| s.stays) }
}

fn line(s: &Skill) -> String {
    let mut notes = vec![if s.on { "on" } else { "off" }];
    notes.extend((s.on && !s.alone).then_some("only starts by its command"));
    format!("- /{} ({}): {}", s.name, notes.join(", "), s.about)
}

impl Inside {
    /// Those this model may know of. One that a model on this PC wrote is nothing for a service online.
    pub fn skills(&self) -> std::result::Result<Vec<Skill>, String> {
        let mut all = self.store().skills().map_err(broke)?;
        all.retain(|s| !(s.stays && self.cloud()));
        Ok(all)
    }

    /// The skill with this command.
    pub fn skill(&self, name: &str) -> std::result::Result<Skill, String> {
        let all = self.skills()?;
        let names: Vec<String> = all.iter().map(|s| s.name.clone()).collect();
        let wanted = command_for(name);
        all.into_iter().find(|s| s.name == wanted).ok_or_else(|| if names.is_empty() { "There are no skills yet.".into() } else { format!("There is no skill \"{name}\". There are: {}.", names.join(", ")) })
    }

    pub fn show_skills(&self, words: &str) -> Did {
        if let Some(s) = Some(words).filter(|w| !w.is_empty()).and_then(|w| self.skill(w).ok()) {
            let own = if s.origin == Origin::Own { " The person made it." } else { "" };
            let shown = json!({ "names": [s.name], "go": { "skill": s.id } });
            return Ok((format!("{}{own}\n\nWhat it says:\n{}", line(&s), s.words), shown));
        }
        let lines: Vec<String> = self.skills()?.iter().filter(|s| super::names::holds(&format!("{} {}", s.name, s.about), words)).map(line).collect();
        let shown = json!({ "count": lines.len(), "go": { "view": "skills" } });
        let how = "The person starts one by typing its command, such as /name, and gets more on the Skills page.";
        Ok((if lines.is_empty() { format!("There is no such skill. {how}") } else { format!("{}\n{how}", lines.join("\n")) }, shown))
    }

    /// Shows a new skill, or a new text for one of the person's own. From then on it tells models what to do, so
    /// nothing is saved before they have read it.
    pub fn draft_skill(&self, name: &str, when: &str, words: &str, shown: &Value) -> Did {
        let mut new: Card = card(name, when, words, !self.cloud())?;
        new.replaces = self.store().skill_named(&new.name).map_err(broke)?.filter(|s| s.origin == Origin::Own).map(|s| s.id);
        Ok((SEEN.into(), with(shown, json!({ "names": [new.name], "skill": new }))))
    }

    pub fn change_skill(&self, name: &str, field: &str, to: &Value, shown: &Value) -> Did {
        let s = self.skill(name)?;
        let switch = || on(to).ok_or_else(|| "\"to\" has to be true or false here.".to_string());
        let change = match field {
            "on" | "" => SkillChange { on: Some(switch()?), ..SkillChange::default() },
            "by_itself" => SkillChange { alone: Some(switch()?), ..SkillChange::default() },
            _ => return Err("Of a skill this can change \"on\" and \"by_itself\". For other words in one of the person's own skills, call add_to_prometheus with what: skill, its name and all of its new text.".into()),
        };
        let shown = with(shown, json!({ "names": [s.name], "field": if change.on.is_some() { "on" } else { "by_itself" }, "go": { "view": "skills" } }));
        let before = skill_as(&s, &change);
        if before == change {
            return Ok(("It is so already.".into(), with(&shown, json!({ "same": true }))));
        }
        let now = skill_as(&self.store().change_skill(&s.id, &change).map_err(broke)?, &change);
        Ok((format!("Done. It counts for the skill \"{}\" from the next question on.", s.name), Back::Skill { id: s.id, before, now }.into(shown)))
    }
}
