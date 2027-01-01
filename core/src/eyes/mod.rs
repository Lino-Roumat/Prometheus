//! Prometheus looks at the games it makes. Nobody can see from reading a game whether it can be played, so each new or
//! changed one is played for a few seconds before its answer ends, also in a chat without a folder. What went wrong
//! goes back to the model, which repairs it, and the pictures go to the person.
//!
//! - `screen.rs`: opens a page on a screen and hears what it found. `camera.js` takes the pictures in the page, and
//!   `measure.js` measures them.
//! - `games.rs`: which pages are games.
//! - `look.rs`: a model looks at the pictures, when it can judge them.
//!
//! What is measured comes first, because it is true for every model. A model of about 12B, the most a normal PC can
//! run, called two of nine good games broken and gave the wrong reason for most of the broken ones (December 2026). So
//! what a model says about a picture only counts after it judged known pictures right.

mod games;
mod look;
pub(crate) mod names;
mod screen;

pub use games::{has_block, has_edit, has_game, has_page, is_game, MadePage};
pub use screen::{Page, Pages, Tried};

use crate::chat::rounds::{Bench, LOOKED};
use crate::chat::{held, Draft, Job, CHANGES};
use crate::plan::{open, Made};
use crate::events::Event;
use crate::problem::Result;
use crate::store::StepState;
use serde_json::json;
use std::collections::HashSet;
use std::sync::Mutex;
use std::time::Duration;

pub const PLAY: &str = "play_game";
pub const LOOK: &str = "look_at_game";

/// A screen only has to read the chat for this.
const FINDING: Duration = Duration::from_secs(5);
/// Games that are played at the end of one answer.
const MOST: usize = 2;
/// How often a model may repair what it made, in one answer.
const REPAIRS: usize = 2;
/// The same when there is a plan to go through.
const WITH_PLAN: usize = 4;
/// As many letters of a change that has no place are said again.
const LINES: usize = 600;

/// What was looked at in one answer.
#[derive(Default)]
pub struct Eyes {
    /// What the games said, so that none is played twice.
    played: HashSet<String>,
    repairs: usize,
    pub(crate) looked: bool,
}

impl Job {
    /// Plays the games of this answer that weren't played yet. Returns what the model is told when something is wrong.
    pub(crate) async fn watch(&self, bench: &mut Bench, draft: &Mutex<Draft>) -> Result<Option<String>> {
        let said = self.watched(bench, draft).await?;
        if let Some(plan) = &mut bench.plan {
            plan.settled = said.is_none();
        }
        Ok(said)
    }

    /// An answer that was cut off, or ran out of steps, still ends with a true list.
    pub(crate) async fn settle(&self, bench: &mut Bench, draft: &Mutex<Draft>) -> Result<()> {
        if let Some(plan) = bench.plan.as_mut().filter(|p| !p.settled) {
            plan.over = true;
            self.watched(bench, draft).await?;
        }
        Ok(())
    }

    async fn watched(&self, bench: &mut Bench, draft: &Mutex<Draft>) -> Result<Option<String>> {
        let Some(eyes) = &bench.eyes else { return Ok(None) };
        let planned = bench.plan.is_some();
        let steps = self.all.store.message(&self.answer)?.steps;
        let (files, body) = (games::changed(&steps), held(draft).body.clone());
        if !games::has_change(&steps) && !games::has_page(&body) {
            return self.look_in_folder(bench, &steps, draft).await;
        }
        // Reconstructing an edit or inlining a sibling script must respect the same boundary as the prompt.
        let history = if self.model.place == crate::models::Place::Cloud {
            Some(self.all.store.history(&self.answer, true)?.into_iter().map(|m| m.id).collect())
        } else { None };
        let event = |ask| Event::Made { ask, chat_id: self.chat.clone(), message_id: self.answer.clone(), body, files, history };
        let made = self.all.made.ask(&self.all.tell, FINDING, event).await.unwrap_or_default();
        // an app is opened as well, when there is a plan for it
        let to_try = |p: &MadePage| planned || games::to_play(&p.html);
        let last = made.iter().rfind(|p| to_try(p)).cloned();
        let new: Vec<MadePage> = made.into_iter().filter(|p| to_try(p) && (p.lost.is_some() || !eyes.played.contains(&p.html))).take(MOST).collect();
        for game in new {
            let said = if game.lost.is_some() { self.not_in(bench, game, draft)? } else { self.play(bench, game, draft).await? };
            if let Some(words) = said {
                return Ok(Some(words));
            }
        }
        if let Some(words) = self.look_in_folder(bench, &steps, draft).await? {
            return Ok(Some(words));
        }
        let Some(MadePage { name, html, file, .. }) = last else { return Ok(None) };
        self.go_through(bench, &Made { name, code: open::page_read(&html), html, folder: None, how: how(file) }, draft).await
    }

    async fn play(&self, bench: &mut Bench, game: MadePage, draft: &Mutex<Draft>) -> Result<Option<String>> {
        let MadePage { name, html, file, .. } = game;
        let Some(eyes) = bench.eyes.as_mut() else { return Ok(None) };
        eyes.played.insert(html.clone());
        let mut step = self.begin(bench, draft, PLAY, json!({ "name": name, "itself": true }))?;
        let Some(tried) = self.all.toolbox.agent.pages.open(&self.all.tell, Page { html: html.clone(), beside: None, script: None }).await else {
            step.0.shown["unopened"] = json!(true);
            self.end(step, StepState::Failed)?;
            return Ok(None);
        };
        let pictures = tried.pictures();
        // without its pictures it is still played
        let shots = self.all.store.add_shots(&self.answer, &pictures).unwrap_or_default();
        let mut problems: Vec<String> = tried.problems().into_iter().cloned().collect();
        if !tried.blocked.is_empty() {
            problems.push(format!("It wants {} from the internet, which no game can reach here. Draw and write everything in the page itself.", tried.blocked.join(", ")));
        }
        (step.0.shown["shots"], step.0.shown["trouble"]) = (json!(shots), json!(problems));
        self.end(step, if problems.is_empty() { StepState::Done } else { StepState::Failed })?;
        if problems.is_empty() {
            return self.look(bench, &name, &pictures, draft).await;
        }
        if bench.plan.as_ref().is_some_and(|p| p.over) {
            return Ok(None);
        }
        let what = format!("Prometheus played {name} for a few seconds, like somebody who tries it for the first time, and this went wrong:\n- {}", problems.iter().map(|p| names::explained(p, &html)).collect::<Vec<_>>().join("\n- "));
        Ok(again(bench, &what, &format!("Find out why, and repair it now. {}", how(file))))
    }

    /// A change that has no place leaves the game as it was, and the model thinks that it is done.
    fn not_in(&self, bench: &mut Bench, game: MadePage, draft: &Mutex<Draft>) -> Result<Option<String>> {
        if bench.plan.as_ref().is_some_and(|p| p.over) || bench.eyes.as_ref().is_none_or(|e| e.repairs > repairs(bench)) {
            return Ok(None);
        }
        let step = self.begin(bench, draft, PLAY, json!({ "name": game.name, "itself": true, "lost": true }))?;
        self.end(step, StepState::Failed)?;
        let lines: String = game.lost.unwrap_or_default().chars().take(LINES).collect();
        let why = if lines.trim().is_empty() { "The marks are not right. Each part needs one line with SEARCH, one with ======= and one with REPLACE, in this order.".into() } else { format!("These lines after SEARCH are not in it exactly like that, or they are in it more than once:\n\n```\n{lines}\n```") };
        let what = format!("Your last change to {} was not put in, so nothing of it is in the game yet. {why}", game.name);
        Ok(again(bench, &what, "Write that whole change again. After SEARCH, copy only one to three lines, exactly as they are in the game now."))
    }

    /// The same for a game in the folder of a project, which `try_page` has played already.
    async fn look_in_folder(&self, bench: &mut Bench, steps: &[crate::store::Step], draft: &Mutex<Draft>) -> Result<Option<String>> {
        let Some(step) = steps.iter().rfind(|s| s.tool == crate::agent::TRY && s.state == StepState::Done && s.shown["unopened"] != true) else { return Ok(None) };
        let shots: Vec<Vec<u8>> = step.shown["shots"].as_array().into_iter().flatten().filter_map(|id| self.all.store.shot(id.as_str()?).ok()).collect();
        let page = step.shown["path"].as_str().unwrap_or("the game").to_string();
        if let Some(words) = self.look(bench, &page, &shots, draft).await? {
            return Ok(Some(words));
        }
        let Some((session, (html, code))) = bench.session.clone().and_then(|s| s.whole(&page).map(|w| (s, w))) else { return Ok(None) };
        let made = Made { name: page, html, code, folder: Some(session.folder.root.clone()), how: "Use edit_file for it.".into() };
        self.go_through(bench, &made, draft).await
    }
}

fn repairs(bench: &Bench) -> usize {
    if bench.plan.is_some() { WITH_PLAN } else { REPAIRS }
}

/// What the model is told, as long as it may still repair something.
fn again(bench: &mut Bench, what: &str, how: &str) -> Option<String> {
    let most = repairs(bench);
    let eyes = bench.eyes.as_mut()?;
    eyes.repairs += 1;
    match eyes.repairs {
        n if n <= most => Some(format!("{LOOKED} {what}\n\n{how}")),
        n if n == most + 1 => Some(format!("{LOOKED} {what}\n\nDon't change it any more now. Say in one or two short sentences what doesn't work yet.")),
        _ => None,
    }
}

/// How the model changes it. A project's file only changes with the tool.
fn how(file: bool) -> String {
    if file { "Use change_project_file for it.".into() } else { CHANGES.into() }
}
