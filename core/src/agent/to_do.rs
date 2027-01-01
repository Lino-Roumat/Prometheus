//! The list of steps of a big job. The model writes it before it starts and ticks off what is done, so it doesn't forget
//! a part, and the person sees how far it is. Each step holds the whole list as it is then, and the last one counts.

use super::look::spec;
use crate::chat::{wish, Wish};
use crate::store::{Message, StepState, Store};
use crate::tools::{At, Missing, Outcome, Tool, ToolSpec};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};

pub const TO_DO: &str = "to_do";

/// A longer list is no help to anybody.
const MOST: usize = 12;
const LONG: usize = 160;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    #[serde(default)]
    pub done: bool,
}

pub struct ToDo {
    store: Arc<Store>,
    /// The chat works in a folder, where nearly everything asked is work.
    folder: bool,
    /// Optional implementation details for this build only. Validation drives any further rounds.
    build: bool,
    /// None until it is used in this answer.
    parts: Mutex<Option<Vec<Part>>>,
    /// How many steps were open when the model was last reminded of them.
    reminded: AtomicUsize,
}

fn plain(name: &str) -> String {
    name.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

/// A step as models write it, without a number or a box in front.
fn tidy(name: &str) -> String {
    let name = name.trim().trim_start_matches(['-', '*', '•', ' ']);
    let name = ["[ ]", "[x]", "[X]"].iter().find_map(|b| name.strip_prefix(b)).unwrap_or(name).trim();
    let bare = name.trim_start_matches(|c: char| c.is_ascii_digit());
    let bare = if bare.len() < name.len() { bare.strip_prefix(['.', ')']).unwrap_or(name) } else { name };
    bare.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(LONG).collect()
}

/// How many things the person wrote below each other.
fn asked(question: &str) -> usize {
    let point = |l: &str| {
        let bare = l.trim_start_matches(|c: char| c.is_ascii_digit());
        let after = if bare.len() < l.len() { bare.strip_prefix(['.', ')']) } else { l.strip_prefix(['-', '*', '•']) };
        after.is_some_and(|rest| rest.starts_with(' ') && !rest.trim().is_empty())
    };
    question.lines().map(str::trim).filter(|l| point(l)).count()
}

/// Small models write a list as text now and then, or a single thing without a list.
fn list(v: &Value) -> Vec<Value> {
    match v {
        Value::Array(all) => all.clone(),
        Value::Null => vec![],
        Value::String(s) => match serde_json::from_str::<Value>(s) {
            Ok(Value::Array(all)) => all,
            _ => s.lines().filter(|l| !l.trim().is_empty()).map(|l| json!(l)).collect(),
        },
        one => vec![one.clone()],
    }
}

fn parts(v: &Value) -> Vec<Part> {
    let read = |v: Value| {
        let name = v.as_str().or_else(|| ["name", "step", "text", "title"].iter().find_map(|n| v[*n].as_str())).unwrap_or("").to_string();
        let done = v["done"] == true || name.trim_start_matches(['-', '*', ' ']).to_lowercase().starts_with("[x]");
        Part { name: tidy(&name), done }
    };
    list(v).into_iter().map(read).filter(|p| !p.name.is_empty()).take(MOST).collect()
}

/// Ticks off by number or by name. The error is for the model.
fn tick(all: &mut [Part], done: &Value) -> Result<(), String> {
    for d in list(done) {
        let said = d.as_str().map(String::from).unwrap_or_else(|| d.to_string());
        let number = said.trim().trim_end_matches('.').parse::<f64>().ok().map(|n| n as usize);
        let at = match number {
            Some(n) => n.checked_sub(1).filter(|n| *n < all.len()),
            None => all.iter().position(|p| plain(&p.name) == plain(&tidy(&said))),
        };
        all[at.ok_or_else(|| format!("There is no step {}. The list has {} steps.", said.trim(), all.len()))?].done = true;
    }
    Ok(())
}

fn open(all: &[Part]) -> Vec<String> {
    all.iter().enumerate().filter(|(_, p)| !p.done).map(|(n, p)| format!("{}. {}", n + 1, p.name)).collect()
}

/// The list a chat ended with, when something in it is still open.
fn left(before: &[Message]) -> Option<Vec<Part>> {
    let last = before.iter().rev().find(|m| m.role == "assistant")?;
    let step = last.steps.iter().rev().find(|s| s.tool == TO_DO && s.state == StepState::Done)?;
    if step.shown["buildPlan"] == true { return None }
    serde_json::from_value::<Vec<Part>>(step.shown["parts"].clone()).ok().filter(|p| p.iter().any(|p| !p.done))
}

impl ToDo {
    pub fn new(store: Arc<Store>, folder: bool) -> ToDo {
        ToDo { store, folder, build: false, parts: Mutex::default(), reminded: usize::MAX.into() }
    }

    pub fn for_build(store: Arc<Store>) -> Self {
        Self { build: true, ..Self::new(store, true) }
    }

    fn parts(&self) -> MutexGuard<'_, Option<Vec<Part>>> {
        self.parts.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn update(&self, inputs: &Value, message: &str) -> Result<(String, Value), String> {
        let new = parts(&inputs["steps"]);
        let mut now = self.parts().clone();
        if !self.build && now.is_none() && new.is_empty() {
            let online = self.store.message(message).map_or(true, |m| m.place != Some(crate::models::Place::Local));
            now = self.store.history(message, online).ok().and_then(|all| left(&all));
        }
        let began = !new.is_empty();
        let mut all = if began {
            // written again with another step in it, what was done stays done
            let was = now.unwrap_or_default();
            new.into_iter().map(|p| Part { done: p.done || was.iter().any(|w| w.done && plain(&w.name) == plain(&p.name)), ..p }).collect()
        } else {
            now.ok_or("There is no list yet. Give the steps first.")?
        };
        tick(&mut all, &inputs["done"])?;
        let left = open(&all);
        let said = match left.first() {
            None => "All steps are done.".into(),
            Some(next) if began => format!("The person sees the list now. Do {next}"),
            Some(next) => format!("{} of {} steps are done. Next: {next}", all.len() - left.len(), all.len()),
        };
        let mut shown = json!({ "parts": all, "began": began && !self.build });
        if self.build { shown["buildPlan"] = json!(true); }
        *self.parts() = Some(all);
        Ok((said, shown))
    }
}

#[async_trait]
impl Tool for ToDo {
    fn spec(&self) -> ToolSpec {
        let inputs = json!({
            "steps": { "type": "array", "items": { "type": "string" }, "description": "All steps in order, each in a few plain words. Only once." },
            "done": { "type": "array", "items": { "type": "integer" }, "description": "Numbers of the steps that are done now" },
        });
        if self.build {
            return spec(TO_DO, "Break the implementation into short ordered actions using steps once. Tick off completed actions by number with done. Pair these updates with file calls. Do not copy requirements, add testing steps or make a separate call just for progress.", inputs, &[]);
        }
        spec(TO_DO, "Your list for a job with three or more parts, which the person sees. Write it before you begin. Tick off a step when it is done, together with your next call.", inputs, &[])
    }
    fn about(&self, question: &str) -> Option<String> {
        if self.build { return None }
        let many = asked(question);
        // elsewhere a small model made a list of three names it was only asked about, and then asked back
        let only_asks = !self.folder && question.contains('?') && wish(question, true) == Wish::Neither;
        (many > 2 && !only_asks).then(|| format!("(These are {many} things. Write them down with to_do first, then begin.)"))
    }
    fn alongside(&self) -> bool {
        // Multiple updates in the same model response must run in order.
        !self.build
    }
    async fn run(&self, inputs: Value, at: &At<'_>) -> Outcome {
        match self.update(&inputs, at.message_id) {
            Ok((said, shown)) => Outcome::done(said, shown),
            Err(e) => Outcome::failed(e, Value::Null),
        }
    }
    async fn missing(&self, said: &str) -> Option<Missing> {
        if self.build { return None }
        let left = open(self.parts().as_ref()?);
        // it may wait for an answer
        if left.is_empty() || said.trim_end().ends_with('?') {
            return None;
        }
        // once more only when something got done since, so that it comes to an end
        if self.reminded.fetch_min(left.len(), Relaxed) <= left.len() {
            return None;
        }
        Some(Missing::GoOn(format!("These steps of your list are still open: {}. Do them now. Tick off with to_do what is done already. If you can't go on without me, say what you need.", left.join("; "))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_read_however_it_was_written() {
        let names = |v: Value| parts(&v).into_iter().map(|p| (p.name, p.done)).collect::<Vec<_>>();
        let both = vec![("Draw the board".to_string(), false), ("Add keys".to_string(), false)];
        for v in [json!(["Draw the board", "Add keys"]), json!(["1. Draw the board", "2) Add  keys"]), json!("[\"Draw the board\", \"Add keys\"]"), json!("- [ ] Draw the board\n- [ ] Add keys"), json!([{ "step": "Draw the board" }, { "name": "Add keys", "done": false }])] {
            assert_eq!(names(v.clone()), both, "{v}");
        }
        assert_eq!(names(json!(["[x] Look", "3D view"])), [("Look".to_string(), true), ("3D view".to_string(), false)]);
        assert!(parts(&json!(null)).is_empty() && parts(&json!([1, ""])).is_empty());
    }

    #[test]
    fn a_question_with_many_points_asks_for_a_list() {
        assert_eq!(asked("Make a page:\n- a title\n* a picture\n  • a map"), 3);
        assert_eq!(asked("1. Repair it\n2) Test it\n10. Say so"), 3);
        assert_eq!(asked("hi\n-5 degrees\n2026 was good\n3.5 is a number\n---\n**Bold**\n- "), 0);
    }

    #[test]
    fn steps_are_ticked_off_by_number_or_name() {
        let mut all = parts(&json!(["Look", "Draw", "Test"]));
        tick(&mut all, &json!([1, "test"])).unwrap();
        assert_eq!(open(&all), ["2. Draw"]);
        tick(&mut all, &json!("2")).unwrap();
        assert!(open(&all).is_empty());
        assert!(tick(&mut all, &json!([4])).unwrap_err().contains("no step 4") && tick(&mut all, &json!([0])).is_err());
    }
}
