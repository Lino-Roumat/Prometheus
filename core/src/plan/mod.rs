//! Plan, check, repair: how a game or an app gets good. A model that is done says so, whether it is true or not. In real
//! builds no card did anything and a sword cut nothing, and the answer said that all was fine.
//!
//! 1. **Plan** (`points.rs`): a short list of what must work, before the first word. The person's own list counts as it is.
//!    They can change it at any time (`change_plan`), and later requests can refer to it.
//! 2. **Check** (`tries.rs`, `core/src/eyes/prove.js`): when the model thinks it is done, each point is tried in the page. A
//!    model that sees the code fresh writes how, and says what to measure before and after. Prometheus does it and compares.
//!    What did not come out as it should is looked at once more, because a check can be wrong as well.
//! 3. **Repair** (`going.rs`): what doesn't work goes back to the model for as long as it gets better, and the best version
//!    stays. The list then says what works and what doesn't.
//!
//! It is only for models that can write a whole game, see `able`.

mod going;
pub(crate) mod open;
mod points;
mod tries;
mod words;
mod work;

pub use going::Going;
pub use points::{Is, Point};
pub use tries::Made;

use crate::chat::rounds::Bench;
use crate::chat::{held, tokens, Draft, Job};
use crate::events::Event;
use crate::problem::{Problem, Result};
use crate::store::{Message, Step, StepState};
use crate::wire::{self, Piece, Request, Turn};
use crate::build::{Build, What};
use crate::models::{Model, Place};
use crate::tools::Tools;
use crate::App;
use going::{Best, Turnout};
use points::Saw;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Mutex;
use words::Odd;

pub const PLAN: &str = "plan";
pub const CHECK: &str = "check_plan";

/// Room for a short list, and for all of the checks together with what a model thinks about them.
const LIST: u32 = 600;
const CHECKS: u32 = 12_000;
/// Less room than this for the checks is not worth a try.
const ROOM: u64 = 5_000;

fn points_of(shown: &Value) -> Vec<Point> {
    serde_json::from_value(shown["points"].clone()).unwrap_or_default()
}

/// Earlier steps remain the source of truth. Stop at the start of this build, even if planning failed.
fn context(history: &[Message]) -> Vec<Point> {
    let plans = history.iter().rev().flat_map(|m| m.steps.iter().rev()).filter(|s| s.tool == PLAN);
    points::context(plans.map(|s| (&s.shown, s.state == StepState::Done)))
}

/// The smallest models often write unreliable checks.
fn able(model: &Model) -> bool {
    !crate::skills::is_tiny(model)
}

/// What the person asked for. A new game can be asked for in the message before, when the model wanted to know more.
fn wish(history: &[Message], begins: bool) -> String {
    let mut said = history.iter().rev().filter(|m| m.role == "user").map(|q| crate::skills::rest(&q.body, q.skill.as_ref()).trim());
    let last = said.next().unwrap_or("");
    match said.next().filter(|_| begins && !crate::build::is_new(last)) {
        Some(first) => format!("{first}\n\n{last}"),
        None => last.into(),
    }
}

/// What the model can still hold besides this, in tokens. None when nobody knows.
fn left(bench: &Bench, talk: &[Turn]) -> Option<u64> {
    bench.hold.memory().map(|m| m.saturating_sub(talk.iter().map(|t| tokens(&t.text)).sum()))
}

impl Job {
    /// Writes the plan, before the first word. Returns what the model reads about it with the question.
    pub(crate) async fn plan(&self, bench: &mut Bench, build: Option<Build>, draft: &Mutex<Draft>, tools: &mut Tools) -> Result<Option<String>> {
        if !able(&self.model) {
            return Ok(None);
        }
        let Some(build) = build else { return Ok(None) };
        let history = self.all.store.history(&self.answer, self.model.place == Place::Cloud)?;
        let before = if build.begins { vec![] } else { context(&history) };
        // the folder of a project can hold a whole program, where no page says whether a change works
        if !build.begins && before.is_empty() && bench.session.as_ref().is_some_and(|s| !s.is_own()) {
            return Ok(None);
        }
        let wish = wish(&history, build.begins);
        let mut step = self.begin(bench, draft, PLAN, json!({ "points": [], "began": build.begins }))?;
        let listed = points::of_list(&wish);
        // A written list needs no rewriting. Only ask about risks if there is earlier work to protect.
        let said = if listed.is_some() && (before.is_empty() || listed.as_ref().is_some_and(|l| l.len() == points::MOST)) {
            String::new()
        } else {
            let ask = if build.begins { words::ask_for_points(&wish) } else { words::ask_what_changes(&wish, &before, listed.is_some()) };
            self.reply(bench, ask, "off", LIST).await.unwrap_or_default()
        };
        let (mut all, requested) = points::current(&wish, listed, &said, &before);
        if build.begins && build.what == What::Game {
            all.splice(0..0, points::of_every_game());
        }
        step.0.shown["points"] = json!(all);
        let id = step.0.id.clone();
        self.end(step, if all.is_empty() { StepState::Failed } else { StepState::Done })?;
        if all.is_empty() {
            return Ok(None);
        }
        let mut going = Going::new(id);
        let mut prompt = words::before(&all, build.begins);
        // A project shelf may have offered a general list before the build was recognized.
        let offered = tools.len();
        tools.retain(|t| t.spec().name != crate::agent::TO_DO);
        if requested >= 3 {
            going.work = Some(self.start_work(bench, draft, build, tools, &mut prompt)?);
        }
        if going.work.is_some() || tools.len() != offered {
            bench.hold.beside(bench.desk.route.memory, tools);
        }
        bench.plan = Some(going);
        Ok(Some(prompt))
    }

    /// The model found out by itself that this is something to build, see `core/src/build/start.rs`.
    pub(crate) async fn plan_late(&self, tools: &mut Tools, bench: &mut Bench, draft: &Mutex<Draft>) -> Result<Option<String>> {
        if bench.session.is_some() || bench.eyes.is_none() {
            return Ok(None);
        }
        bench.session = tools.iter().find_map(|t| t.began());
        let build = bench.session.is_some().then_some(Build { what: What::App, begins: true });
        self.plan(bench, build, draft, tools).await
    }

    /// The list as it is now. The person may have changed it meanwhile.
    fn points(&self, plan: &str) -> Result<Vec<Point>> {
        Ok(points_of(&self.all.store.step(plan)?.1.shown))
    }

    /// Writes down what is known about these points. What the person changed meanwhile stays as they want it.
    fn know(&self, plan: &str, known: &[Point]) -> Result<()> {
        let step = self.all.store.change_shown(plan, |shown| {
            let now = points_of(shown).into_iter().map(|p| known.iter().find(|k| k.text == p.text).cloned().unwrap_or(p));
            shown["points"] = json!(now.collect::<Vec<_>>());
        })?;
        (self.all.tell)(Event::Step { chat_id: self.chat.clone(), message_id: self.answer.clone(), step });
        Ok(())
    }

    /// Tries each point in this page. Returns what the model is told when it should go on.
    pub(crate) async fn go_through(&self, bench: &mut Bench, made: &Made, draft: &Mutex<Draft>) -> Result<Option<String>> {
        let Some(mut going) = bench.plan.take() else { return Ok(None) };
        let said = self.try_points(&mut going, bench, made, draft).await;
        bench.plan = Some(going);
        said
    }

    async fn try_points(&self, going: &mut Going, bench: &mut Bench, made: &Made, draft: &Mutex<Draft>) -> Result<Option<String>> {
        let quiet = going.over;
        // the model looked at it again and left it as it is
        if !going.is_new(&made.code) {
            let Some(best) = going.given_up() else { return Ok(None) };
            return self.go_back(going, bench, best, made, quiet, draft).await;
        }
        // Capture the candidate before verification can overlap a manual save.
        let files = bench.session.as_ref().filter(|_| made.folder.is_some()).and_then(|s| s.keep());
        let before = self.points(&going.plan)?;
        self.progress(going, None)?;
        let mut points = before.clone();
        let mut step = self.begin(bench, draft, CHECK, json!({ "name": made.name, "itself": true, "of": points.len() }))?;
        let opened = self.look_at_points(bench, made, &mut points).await;
        let opened = match opened {
            Ok(o) => o,
            Err(p) => {
                step.0.shown["unopened"] = json!(true);
                self.end(step, StepState::Failed)?;
                // without a model app there is nothing more to do here either
                return if p.code == "stopped" { Err(p) } else { Ok(None) };
            }
        };
        if !opened {
            step.0.shown["unopened"] = json!(true);
            self.end(step, StepState::Failed)?;
            return Ok(None);
        }
        self.know(&going.plan, &points)?;
        self.progress(going, Some(&points))?;
        let count = |is| points.iter().filter(|p| p.is == Some(is)).count();
        (step.0.shown["works"], step.0.shown["broken"]) = (json!(count(Is::Works)), json!(count(Is::Broken)));
        step.0.shown["points"] = json!(points.iter().map(|p| json!({ "text": p.text, "own": p.own, "is": p.is, "saw": p.saw, "why": p.why })).collect::<Vec<_>>());
        self.end(step, if count(Is::Broken) == 0 { StepState::Done } else { StepState::Failed })?;

        let lost: Vec<usize> = (0..points.len()).filter(|n| going.rounds > 0 && points[*n].is == Some(Is::Broken) && before.get(*n).is_some_and(|b| b.is == Some(Is::Works))).collect();
        let body = held(draft).body.len();
        Ok(match going.next(Best { points: points.clone(), body, files, code: made.code.clone(), folder: made.folder.is_some() }) {
            Turnout::Done => None,
            Turnout::Repair => Some(words::repair(&made.name, &points, &lost, &made.how)),
            Turnout::Over(None) => Some(words::over(&points, false)),
            Turnout::Over(Some(best)) => self.go_back(going, bench, best, made, quiet, draft).await?,
        })
    }

    async fn go_back(&self, going: &mut Going, bench: &Bench, best: Best, made: &Made, quiet: bool, draft: &Mutex<Draft>) -> Result<Option<String>> {
        let back = self.put_back(bench, &best, draft).await?;
        let mut points = best.points;
        if back {
            going.restored(Some(best.code), true);
        } else {
            // Neither previous score describes a mixed folder. Replay only the existing
            // checks locally. A missing page or unavailable screen leaves results unknown.
            points = self.points(&going.plan)?;
            let actual = bench.session.as_ref().and_then(|s| s.whole(&made.name));
            going.restored(actual.as_ref().map(|(_, code)| code.clone()), false);
            for p in &mut points {
                p.is = Some(Is::Unclear);
                p.saw.clear();
                p.why = None;
            }
            if let Some((html, code)) = actual {
                let current = Made { html, code, ..made.clone() };
                for p in &mut points {
                    for check in &p.checks {
                        let Some(result) = tries::twice(&self.all.toolbox.agent.pages, &self.all.tell, &current, check).await else {
                            p.saw.clear();
                            break;
                        };
                        p.saw.push(result.saw);
                    }
                    p.judge();
                }
            }
        }
        self.know(&going.plan, &points)?;
        self.progress(going, Some(&points))?;
        Ok((!quiet).then(|| {
            let mut said = words::over(&points, back);
            if !back {
                said.push_str(" Tell the person the earlier version could not be fully restored. Results marked unclear are unverified.");
            }
            said
        }))
    }

    /// False when no screen could open the page.
    async fn look_at_points(&self, bench: &Bench, made: &Made, points: &mut [Point]) -> Result<bool> {
        let (pages, tell) = (&self.all.toolbox.agent.pages, &self.all.tell);
        let missing: Vec<usize> = (0..points.len()).filter(|n| points[*n].checks.is_empty()).collect();
        let mut talk = words::ask_for_checks(points, &if missing.is_empty() { (0..points.len()).collect::<Vec<_>>() } else { missing.clone() }, &made.code);
        // the model needs room for what it writes, too
        let fits = |talk: &[Turn]| left(bench, talk).is_none_or(|l| l > ROOM);
        if !missing.is_empty() && fits(&talk) {
            let said = self.reply(bench, talk.clone(), "low", CHECKS).await?;
            for (n, code) in words::checks_in(&said) {
                if missing.contains(&n) {
                    points[n].checks.push(code);
                }
            }
            talk.push(Turn::new("assistant", said));
        } else if missing.is_empty() {
            let all: Vec<&str> = points.iter().flat_map(|p| &p.checks).map(String::as_str).collect();
            talk.push(Turn::new("assistant", format!("```js\n{}\n```", all.join("\n\n"))));
        }
        // the place of the point, the place of its check, and what happened
        let mut odd: Vec<(usize, usize, String)> = vec![];
        for (n, p) in points.iter_mut().enumerate() {
            let knew = p.why.is_some();
            p.saw.clear();
            for (c, code) in p.checks.iter().enumerate() {
                let Some(came) = tries::twice(pages, tell, made, code).await else { return Ok(false) };
                if came.broke || (came.saw.is == Is::Broken && !knew) {
                    let note = came.saw.note.as_deref().unwrap_or("");
                    odd.push((n, c, if came.broke { format!("It broke off: {note}\nThe page showed then: {}", came.shows) } else { format!("Before: {}. After: {}. {note}", came.saw.before, came.saw.after) }));
                }
                p.saw.push(came.saw);
            }
        }
        if !odd.is_empty() && fits(&talk) {
            let asked: Vec<Odd> = odd.iter().map(|(n, c, happened)| Odd { point: *n, code: &points[*n].checks[*c], happened: happened.clone() }).collect();
            talk.push(Turn::new("user", words::ask_again(&asked)));
            let said = self.reply(bench, talk, "low", CHECKS).await?;
            let mut again = words::checks_in(&said);
            for (n, why) in words::faults_in(&said) {
                if let Some(p) = points.get_mut(n) {
                    p.why = Some(why);
                }
            }
            let heard = !said.trim().is_empty();
            for (n, c, _) in &odd {
                let p = &mut points[*n];
                if let Some(code) = tries::instead(&mut again, *n, &p.checks, *c) {
                    let Some(came) = tries::twice(pages, tell, made, &code).await else { return Ok(false) };
                    // one that breaks off says less than what was measured and found in the code
                    if !came.broke || p.why.is_none() || p.saw[*c].is != Is::Broken {
                        p.saw[*c] = came.saw;
                        p.checks[*c] = code;
                    }
                }
                // a false alarm makes the builder break what is fine, so what nobody finds in the code stays open
                match p.saw[*c].is {
                    Is::Broken if heard && p.why.is_none() => p.saw[*c].is = Is::Unclear,
                    Is::Unclear if p.why.is_some() && p.saw[*c].stuck() => p.saw[*c].is = Is::Broken,
                    _ => {}
                }
            }
        }
        for p in points.iter_mut() {
            p.judge();
            // what broke off is written anew next time
            if p.is == Some(Is::Unclear) {
                let keep: Vec<bool> = p.saw.iter().map(|s: &Saw| s.is != Is::Unclear).collect();
                let mut at = 0;
                p.checks.retain(|_| { at += 1; keep[at - 1] });
            }
        }
        Ok(true)
    }

    /// Puts the best version in the place of the last one. False when that can't be done.
    async fn put_back(&self, bench: &Bench, best: &Best, draft: &Mutex<Draft>) -> Result<bool> {
        if best.folder {
            let (Some(session), Some(files)) = (&bench.session, &best.files) else { return Ok(false) };
            return Ok(session.put_back(files.clone(), &self.chat, &self.answer).await);
        }
        let at = held(draft).back_to(best.body);
        self.all.store.steps_until(&self.answer, at as i64)?;
        self.save(draft)?;
        Ok(true)
    }

    /// Asks the model something of its own, which is no part of the answer.
    async fn reply(&self, bench: &Bench, turns: Vec<Turn>, effort: &str, most: u32) -> Result<String> {
        let route = &bench.desk.route;
        // some apps refuse to begin when it might not fit
        let most = left(bench, &turns).map_or(most, |l| most.min((l as u32).max(LIST)));
        let request = Request {
            dialect: route.dialect,
            url: route.url.clone(),
            key: bench.desk.key.clone(),
            model: route.model.clone(),
            turns,
            effort: self.model.effort(effort),
            memory: route.ask_memory,
            max_tokens: Some(most),
            temperature: Some(0.0),
            tools: vec![],
            no_more_tools: false,
        };
        let mut said = String::new();
        wire::stream(&request, &mut |p| if let Piece::Text(t) = p { said.push_str(&t) }).await.map_err(|p| p.app(&self.model.source_name))?;
        Ok(said)
    }
}

#[derive(Deserialize)]
struct Change {
    /// The step with the plan.
    id: String,
    points: Vec<String>,
}

impl App {
    /// The person changed the plan. What is being built now is gone through by the new one, and the next answer goes on
    /// with it.
    pub(crate) fn change_plan(&self, args: Value) -> Result<Value> {
        let c: Change = serde_json::from_value(args)?;
        let (message, step) = self.store.step(&c.id)?;
        if step.tool != PLAN {
            return Err(Problem::new("bad_request"));
        }
        let step: Step = self.store.change_shown(&c.id, |shown| shown["points"] = json!(points::changed(&points_of(shown), &c.points)))?;
        let chat_id = self.store.message(&message)?.chat_id;
        (self.answers.tell)(Event::Step { chat_id, message_id: message, step: step.clone() });
        Ok(json!(step))
    }
}
