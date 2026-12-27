//! The person's own skills: written by them, or by a model that shows them first. Only a click of the person saves one.

use super::check::check;
use super::read::{command, Read};
use crate::calls::answer;
use crate::events::Event;
use crate::problem::{Problem, Result};
use crate::store::{NewSkill, Origin, Skill, SkillUse, Step};
use crate::App;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// What a card with a new skill holds.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Card {
    pub name: String,
    pub when: String,
    pub words: String,
    /// A model on this PC wrote it, so it stays here until the person says something else.
    #[serde(default)]
    pub stays: bool,
    /// One of the person's own with this name, which gets these words then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<String>,
    /// What the person did with it: "saved" or "dropped".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
}

/// The longest skill somebody can write here, in letters.
const LONGEST: usize = 100_000;

/// A new skill as a model wrote it, for the person to look over. `Err` is for the model.
pub(crate) fn card(name: &str, when: &str, words: &str, stays: bool) -> std::result::Result<Card, String> {
    // some write the whole file, with its head
    let read = super::read::read(words, name);
    let name = if name.trim().is_empty() { read.name.clone() } else { command(name) };
    let (first, rest) = read.words.split_once('\n').unwrap_or(("", &read.words));
    // small models often write when to use it above the steps, and something shorter where it belongs
    let (when, words) = if first.to_lowercase().starts_with("use when") && !when.to_lowercase().contains("when") {
        (first.trim().to_string(), rest.trim().to_string())
    } else {
        (if when.trim().is_empty() { read.about.clone() } else { when.trim().to_string() }, read.words.clone())
    };
    if name.is_empty() {
        return Err("Give the skill a short name.".into());
    }
    if words.chars().count() < 20 {
        return Err("Write into \"text\" how to do it, step by step, so that it can be done again without knowing this conversation.".into());
    }
    Ok(Card { name, when, words, stays, replaces: None, end: None })
}

#[derive(Deserialize)]
pub(super) struct Write {
    /// None makes a new one.
    id: Option<String>,
    name: String,
    when: String,
    words: String,
    /// The step with the card it comes from.
    step: Option<String>,
}

impl App {
    pub(super) fn write_skill(&self, w: Write) -> Result<Value> {
        let (name, words) = (command(&w.name), w.words.trim());
        if name.is_empty() || words.is_empty() {
            return Err(Problem::new("skill_empty"));
        }
        if words.chars().count() > LONGEST {
            return Err(Problem::new("skill_too_big").app(&name));
        }
        let old: Option<Skill> = w.id.as_deref().map(|id| self.store.skill(id)).transpose()?;
        let taken = self.store.skill_named(&name)?.is_some_and(|s| Some(&s.id) != old.as_ref().map(|o| &o.id));
        if taken {
            return Err(Problem::new("skill_name_taken").app(&name));
        }
        let from = w.step.as_deref().map(|s| self.draft(s)).transpose()?;
        let files = old.as_ref().map(|o| self.store.skill_files(&o.id)).transpose()?.unwrap_or_default();
        let when = w.when.split_whitespace().collect::<Vec<_>>().join(" ");
        let read = Read { name: name.clone(), about: when.clone(), words: words.into(), ..Read::default() };
        let new = NewSkill {
            name,
            about: when.clone(),
            when: String::new(),
            words: words.into(),
            short: None,
            maker: String::new(),
            icon: old.as_ref().map_or(String::new(), |o| o.icon.clone()),
            origin: Origin::Own,
            needs: check(&read, &files).needs,
            alone: !when.is_empty(),
            stays: old.as_ref().map_or(from.as_ref().is_some_and(|(_, _, c)| c.stays), |o| o.stays),
            files,
        };
        let saved = match &old {
            Some(o) if o.origin == Origin::Own => self.store.rewrite_skill(&o.id, &new)?,
            // what somebody else made stays as they made it
            Some(_) => return Err(Problem::new("bad_request")),
            None => self.store.add_skills(&[new])?.remove(0),
        };
        if let Some((message, step, card)) = from {
            self.close_draft(&message, step, Card { name: saved.name.clone(), when: saved.about.clone(), words: saved.words.clone(), end: Some("saved".into()), ..card }, "The person saved this skill.")?;
        }
        answer(saved)
    }

    /// The card of a step, while the person has not decided.
    fn draft(&self, step: &str) -> Result<(String, Step, Card)> {
        let (message, step) = self.store.step(step)?;
        let card: Card = serde_json::from_value(step.shown["skill"].clone()).map_err(|_| Problem::new("bad_request"))?;
        if card.end.as_deref() == Some("saved") {
            return Err(Problem::new("skill_saved_already"));
        }
        Ok((message, step, card))
    }

    pub(super) fn drop_draft(&self, step: &str) -> Result<Value> {
        let (message, step, card) = self.draft(step)?;
        self.close_draft(&message, step, Card { end: Some("dropped".into()), ..card }, "The person looked at this skill and did not save it.")?;
        Ok(Value::Null)
    }

    fn close_draft(&self, message: &str, mut step: Step, card: Card, told: &str) -> Result<()> {
        step.shown["skill"] = json!(card);
        self.store.save_shown(&step, told)?;
        let chat_id = self.store.message(message)?.chat_id;
        (self.answers.tell)(Event::Step { chat_id, message_id: message.into(), step });
        Ok(())
    }

    /// One that is only being tried, for a question.
    pub(super) fn draft_use(&self, step: &str) -> Result<SkillUse> {
        let (_, _, c) = self.draft(step)?;
        Ok(SkillUse { name: c.name, words: c.words, stays: c.stays })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_to_use_it_goes_where_it_belongs() {
        let c = card("Weekly report", "Weekly report to the boss", "Use when the person asks for a report.\n\n1. Ask what got done.\n2. Ten lines.", true).unwrap();
        assert_eq!((c.name.as_str(), c.when.as_str(), c.words.as_str()), ("weekly-report", "Use when the person asks for a report.", "1. Ask what got done.\n2. Ten lines."));
        let c = card("x", "When I say so", "Use when nobody looks.\nThen do this and that.", false).unwrap();
        assert_eq!((c.when.as_str(), c.words.starts_with("Use when")), ("When I say so", true));
        assert!(card("x", "", "Too short.", false).is_err());
    }
}
