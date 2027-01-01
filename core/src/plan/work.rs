//! Progress belongs to this answer. Only the checklist can establish that a result works.
use super::{Going, Is, Point};
use crate::agent::{Task, ToDo, TO_DO};
use crate::build::{Build, What};
use crate::chat::rounds::Bench;
use crate::chat::{Draft, Job};
use crate::events::Event;
use crate::problem::Result;
use crate::store::StepState;
use crate::tools::Tools;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

fn task(name: &str, done: bool) -> Task {
    Task { name: name.into(), done }
}

fn initial(build: Build) -> Value {
    let action = match (build.what, build.begins) {
        (What::Game, true) => "Build the playable game",
        (What::App, true) => "Build the working app",
        (What::Game, false) => "Update the game",
        (What::App, false) => "Update the app",
    };
    json!({ "buildPlan": true, "began": true, "parts": [
        task("Identify the requested features", true), task(action, false), task("Run the checks", false)
    ] })
}

/// A page is available. Recompute from the current evidence, including after a rollback.
/// A completed run does not mean every check passed. Unclear results stay in the checklist.
fn checked(shown: &mut Value, results: Option<&[Point]>) {
    let mut failures: Vec<String> = serde_json::from_value(shown["failures"].clone()).unwrap_or_default();
    let Some(parts) = shown["parts"].as_array_mut().filter(|p| p.len() >= 3) else { return };
    parts[1]["done"] = json!(true);
    let Some(points) = results else { return };
    parts[2]["done"] = json!(true);
    for p in points.iter().filter(|p| p.is == Some(Is::Broken)) {
        if !failures.contains(&p.text) { failures.push(p.text.clone()); }
    }
    if !failures.is_empty() {
        // Unrelated unclear points neither prove nor invalidate a specific repair.
        let fixed = failures.iter().all(|text| points.iter().any(|p| &p.text == text && p.is == Some(Is::Works)));
        parts.truncate(3);
        parts.push(json!(task("Repair and recheck failures", fixed)));
        shown["failures"] = json!(failures);
    }
}

impl Job {
    /// Start a real to_do timeline entry even when the model only writes an inline page.
    /// File-capable models can refine the implementation alongside their existing calls.
    pub(super) fn start_work(&self, bench: &mut Bench, draft: &Mutex<Draft>, build: Build, tools: &mut Tools, prompt: &mut String) -> Result<String> {
        let step = self.begin(bench, draft, TO_DO, initial(build))?;
        let id = step.0.id.clone();
        self.end(step, StepState::Done)?;
        let files = tools.iter().any(|t| t.writes_files());
        if files {
            tools.push(Arc::new(ToDo::for_build(self.all.store.clone())));
            prompt.push_str("\n(Plan the work with to_do alongside your first file call. Update it alongside later calls. The list above is for verification and repair only.)");
        }
        Ok(id)
    }

    pub(super) fn progress(&self, going: &Going, results: Option<&[Point]>) -> Result<()> {
        let Some(id) = &going.work else { return Ok(()) };
        let step = self.all.store.change_shown(id, |shown| checked(shown, results))?;
        (self.all.tell)(Event::Step { chat_id: self.chat.clone(), message_id: self.answer.clone(), step });
        Ok(())
    }
}

#[test]
fn a_rollback_can_reopen_a_repair_and_uncertainty_cannot_close_it() {
    let mut shown = initial(Build { what: What::App, begins: true });
    let mut point = Point::new("The timer resets");
    for status in [Is::Broken, Is::Works, Is::Broken, Is::Unclear, Is::Works] {
        point.is = Some(status);
        checked(&mut shown, Some(std::slice::from_ref(&point)));
        assert_eq!(shown["parts"].as_array().unwrap().len(), 4);
        assert_eq!(shown["parts"][3]["done"], status == Is::Works);
    }
}
