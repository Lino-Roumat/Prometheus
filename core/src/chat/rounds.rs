//! Writing an answer. A model that uses tools does so in rounds: it asks for tools, reads what they found,
//! and goes on until it asks for nothing more. Long tasks take many rounds, so this also keeps the
//! conversation small enough and gets a model going again that was cut off.

use super::count::Count;
use super::draft::{held, Draft};
use super::fit::{cost, described, fit, make_room, Hold};
use super::job::{Desk, Job};
use super::prompt;
use crate::events::{Event, Phase};
use crate::agent::Session;
use crate::eyes::Eyes;
use crate::models::Place;
use crate::plan::Going;
use crate::problem::Result;
use crate::store::{new_id, StepState};
use crate::threads;
use crate::tools::{Missing, Next, Tools, CALCULATE};
use crate::wire::{self, Ended, Request, ToolCall, Turn};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How often the screen gets new words, and how often they are saved.
const SHOW: Duration = Duration::from_millis(40);
const SAVE: Duration = Duration::from_millis(500);
/// How often it is looked whether a model goes round in circles.
const LOOK: Duration = Duration::from_secs(5);

/// Said when a model stops without a word after it used tools, as small ones do.
const GO_ON: &str = "Now answer my question, using what you found.";
const NO_MORE: &str = "That was the last step for one answer. Say what is done now and what is still left to do. I can ask you to go on.";
const REPEATS: &str = "These calls keep repeating. Stop here. Summarize the results, any failures and what remains unverified.";
const FAILS: &str = "These calls keep failing. Stop here. Say what is done, what did not work and why, and what is still left to do.";
/// How often one answer is helped along after a cut, and how often it is made smaller after a refusal.
const CUTS: usize = 3;
const REFUSALS: usize = 4;
/// Said before what went wrong when Prometheus tried what the model made.
pub(crate) const LOOKED: &str = "Not done yet.";
/// How often Prometheus looks after a model that thinks it is done, in one answer.
const CHECKS: usize = 4;
/// This many rounds in a row in which nothing worked, and it won't get any further.
const FAILED: usize = 8;
/// Words between steps that are no longer than this only say what comes next.
const ASIDE: usize = 300;
/// The same call, or the same result of a calculation, this many times in a row, and it won't stop by itself.
const LOST: usize = 5;

/// Prometheus speaks, not the person.
pub fn aside(words: impl Into<String>) -> Turn {
    Turn { aside: true, ..Turn::new("user", words) }
}

fn after_cut(during: Option<&str>) -> String {
    match during {
        Some(tool) => format!("Your call of {tool} was cut off because it was too long, so nothing was done. Do it in smaller parts."),
        None => "You were cut off there because it got too long. Go on from where you stopped, and keep it short.".into(),
    }
}

/// Detect short cycles of unchanged read calls such as list, search, list, search.
/// Check whole rounds, stopping at a user message. A write or a status poll breaks the cycle.
fn repeated_reads(turns: &[Turn], calls: &[ToolCall], tools: &Tools) -> bool {
    let batches: Vec<_> = std::iter::once(calls).chain(turns.iter().rev().take_while(|t| t.role != "user")
        .filter(|t| !t.calls.is_empty()).map(|t| t.calls.as_slice())).take(12).collect();
    for width in 1..=4 {
        if batches.len() < width * 3 || (width == 1 && calls.len() == 1) {
            continue;
        }
        let same = |a: &[ToolCall], b: &[ToolCall]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| {
            x.name == y.name && (x.inputs == y.inputs || x.read_inputs().is_some_and(|v| y.read_inputs() == Some(v)))
        });
        if (width..width * 3).all(|i| same(batches[i], batches[i % width]))
            && batches[..width].iter().flat_map(|b| b.iter()).all(|c| tools.iter().any(|t| {
                !t.repeats() && t.deed() == crate::tools::Deed::Looked && t.spec().name == c.name
            })) {
            return true;
        }
    }
    false
}

fn is_lost(turns: &[Turn], calls: &[ToolCall], tools: &Tools) -> bool {
    if repeated_reads(turns, calls, tools) {
        return true;
    }
    let [call] = calls else { return false };
    let may = tools.iter().any(|t| t.repeats() && t.spec().name == call.name);
    let before = || turns.iter().rev().take_while(|t| t.role != "user").filter_map(|t| t.of.as_ref().map(|c| (c, &t.text))).take_while(|(c, _)| c.name == call.name);
    let same = before().take_while(|(c, _)| c.inputs == call.inputs || call.read_inputs().is_some_and(|v| c.read_inputs() == Some(v))).count();
    // a small model writes the same mistake again and again in other words
    let stuck = call.name == CALCULATE && before().zip(before().skip(1)).take_while(|((_, a), (_, b))| a == b).count() + 1 >= LOST;
    !may && (same + 1 >= LOST || stuck)
}

/// How an answer came to its end.
pub struct Written {
    /// The answer is there, but there is something to say about it. The code of a problem.
    pub but: Option<&'static str>,
    /// Not `GoOn` when it ended with something on the screen, so it may be without words.
    pub next: Next,
    pub desk: Desk,
}

/// What an answer is written with, from its first round to its last.
pub struct Bench {
    reminded: bool,
    /// None when the games of this answer are not played, see `core/src/eyes`.
    pub eyes: Option<Eyes>,
    /// The list of what must work, when a game or an app is built, see `core/src/plan`.
    pub plan: Option<Going>,
    /// The folder a game or an app is built in.
    pub session: Option<Arc<Session>>,
    pub desk: Desk,
    pub hold: Hold,
    pub count: Count,
    /// The rounds that had steps, so that each has a number of its own.
    pub steps: i64,
    /// The most it may write in one go. None leaves that to the model app.
    pub most: Option<u32>,
    /// How hard the model thinks in each round, in the words of its app.
    pub effort: Option<String>,
}

/// What a model said when it asked for nothing more.
pub struct Said {
    pub text: String,
    /// What it said before that is long enough to be a part of the answer, see `src/steps/say.ts`.
    pub before: String,
    pub cut_short: bool,
    /// Prometheus ended it before the model did. The code of a problem.
    pub ended: Option<&'static str>,
    pub next: Next,
    /// Everything it had read by then.
    pub turns: Vec<Turn>,
}

impl Said {
    pub fn whole(&self) -> String {
        [self.before.as_str(), &self.text].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>().join("\n\n")
    }

    /// What there is to say about it, see `Written`.
    pub fn but(&self) -> Option<&'static str> {
        self.cut_short.then_some("cut_short").or(self.ended)
    }
}

/// What the model reads first, as long as it fits.
type Read<'a> = &'a (dyn Fn(&Hold, &Tools) -> Result<Vec<Turn>> + Send + Sync);

impl Job {
    pub async fn write(&self, draft: &Mutex<Draft>, mut tools: Tools) -> Result<Written> {
        let mut bench = self.bench(&mut tools).await?;
        bench.eyes = (!self.review).then(Eyes::default);
        let plan = if self.review { None } else { self.plan(&mut bench, self.build, draft, &mut tools).await? };
        let read = |hold: &Hold, tools: &Tools| {
            let mut turns = self.read(hold, tools)?;
            turns.last_mut().into_iter().zip(&plan).for_each(|(question, plan)| question.text += &format!("\n\n{plan}"));
            Ok(turns)
        };
        let said = self.rounds(draft, &mut bench, tools, 1, &read).await?;
        self.settle(&mut bench, draft).await?;
        Ok(Written { but: said.but(), next: said.next, desk: bench.desk })
    }

    fn listed_only(&self) -> Result<bool> {
        let steps = self.all.store.message(&self.answer)?.steps;
        Ok(steps.iter().any(|s| matches!(s.tool.as_str(), "list_files" | "list_github" | "read_github" | "find_text"))
            && !steps.iter().any(super::review::read))
    }

    pub async fn bench(&self, tools: &mut Tools) -> Result<Bench> {
        let desk = self.sit_down().await?;
        make_room(tools, desk.route.memory);
        let hold = Hold::new(desk.route.memory, tools);
        Ok(Bench { reminded: false, eyes: None, plan: None, session: self.session.clone(), desk, hold, count: Count::default(), steps: 0, most: None, effort: self.model.effort(&self.effort) })
    }

    /// Goes on until the model asks for nothing more. `patience` is how many times more rounds than usual it may take.
    pub async fn rounds(&self, draft: &Mutex<Draft>, bench: &mut Bench, mut tools: Tools, patience: usize, read: Read<'_>) -> Result<Said> {
        bench.hold.beside(bench.desk.route.memory, &tools);
        let mut turns = read(&bench.hold, &tools)?;
        let (mut round, mut silent, mut cuts, mut refusals, mut checks, mut failed, mut before) = (0, 0, 0, 0, 0, 0, String::new());
        let mut ended = None;
        loop {
            self.phase(Phase::Reading);
            let limit = tools.iter().map(|t| t.rounds()).max().unwrap_or(0) * patience;
            let route = &bench.desk.route;
            let request = Request {
                dialect: route.dialect,
                url: route.url.clone(),
                key: bench.desk.key.clone(),
                model: route.model.clone(),
                turns,
                effort: bench.effort.clone(),
                memory: route.ask_memory,
                max_tokens: bench.most,
                temperature: None,
                tools: tools.iter().map(|t| t.spec()).collect(),
                no_more_tools: round >= limit || silent > 1 || ended.is_some(),
            };
            let end = self.listen(&request, draft, &tools).await;
            let last = request.no_more_tools;
            turns = request.turns;
            let end = match end {
                Err(p) if p.code == "no_tools" && round == 0 => {
                    self.all.no_tools.lock().unwrap().insert(self.model.key.clone());
                    (self.all.tell)(Event::Models);
                    tools.clear();
                    bench.hold.beside(bench.desk.route.memory, &tools);
                    turns = read(&bench.hold, &tools)?;
                    continue;
                }
                // our guess of what fits was too high
                Err(p) if p.code == "too_long" && refusals < REFUSALS => {
                    refusals += 1;
                    bench.hold.refused(&turns);
                    if round == 0 && checks == 0 {
                        turns = read(&bench.hold, &tools).map_err(|_| p)?;
                    } else {
                        fit(&mut turns, bench.hold.memory()).map_err(|_| p)?;
                    }
                    continue;
                }
                end => end?,
            };
            bench.hold.counted(&turns, &tools, end.read);
            let mut wrote = held(draft).end_round();
            held(draft).usage = bench.count.add(&end, &wrote, bench.desk.route.memory, || turns.iter().map(cost).sum::<u64>() + described(&tools));
            if last {
                wrote.calls.clear();
            }
            if end.stuck {
                return Ok(Said { text: wrote.text, before, cut_short: false, ended: Some("in_circles"), next: Next::GoOn, turns });
            }
            let part = wrote.text.chars().count() > ASIDE || wrote.text.contains("```");
            let mut keep = |text: &str| {
                if part {
                    before.push_str(if before.is_empty() { "" } else { "\n\n" });
                    before.push_str(text);
                }
            };
            // it thinks it is done. A model without tools has no rounds, but it repairs a game in its words
            let over = last && (ended.is_some() || !tools.is_empty());
            if wrote.calls.is_empty() && !over && !end.cut_short && !wrote.text.is_empty() && checks < if bench.plan.is_some() { 2 * CHECKS } else { CHECKS } {
                if let Some((words, check)) = self.missing(&tools, &wrote.text, bench, &turns, draft).await? {
                    checks += usize::from(check);
                    keep(&wrote.text);
                    turns.push(Turn::new("assistant", wrote.text));
                    turns.push(aside(words));
                    fit(&mut turns, bench.hold.memory())?;
                    continue;
                }
            }
            if wrote.calls.is_empty() {
                // only a task is helped along: a plain answer that was cut off says so to the person
                let cut = end.cut_short && !last && cuts < CUTS && (round > 0 || end.during.is_some());
                let nothing = !end.cut_short && round > 0 && wrote.text.is_empty() && silent < 2;
                if !cut && !nothing {
                    return Ok(Said { text: wrote.text, before, cut_short: end.cut_short, ended, next: Next::GoOn, turns });
                }
                if cut {
                    cuts += 1;
                    // some models refuse an empty turn, and two questions in a row
                    turns.push(Turn::new("assistant", if wrote.text.is_empty() { "(cut off)" } else { &wrote.text }));
                    turns.push(aside(after_cut(end.during.as_deref())));
                } else {
                    silent += 1;
                    if turns.last().is_some_and(|t| t.role != "user") {
                        turns.push(aside(GO_ON));
                    }
                }
                fit(&mut turns, bench.hold.memory())?;
                continue;
            }
            (round, silent) = (round + 1, 0);
            bench.steps += 1;
            let lost = is_lost(&turns, &wrote.calls, &tools);
            tools.iter().for_each(|t| wrote.calls.iter().for_each(|c| t.called(&c.name)));
            self.more(&mut tools, bench);
            let results = self.use_tools(&tools, &wrote.calls, bench.steps, &turns, draft, &mut bench.desk).await?;
            keep(&wrote.text);
            if results.next != Next::GoOn {
                return Ok(Said { text: if part { String::new() } else { wrote.text }, before, cut_short: false, ended: None, next: results.next, turns });
            }
            self.more(&mut tools, bench);
            turns.push(Turn { calls: wrote.calls, thinking: wrote.thinking, sealed: wrote.sealed, ..Turn::new("assistant", wrote.text) });
            turns.extend(results.turns);
            turns.extend(self.plan_late(&mut tools, bench, draft).await?.map(aside));
            failed = if results.failed { failed + 1 } else { 0 };
            if lost || failed >= FAILED {
                ended = Some("in_circles");
                turns.push(aside(if lost { REPEATS } else { FAILS }));
            } else if round >= limit {
                ended = Some("step_limit");
                turns.push(aside(NO_MORE));
            } else if let Some(words) = threads::meanwhile(self, false)? {
                turns.push(aside(words));
            }
            fit(&mut turns, bench.hold.memory())?;
        }
    }

    /// What the model is told when it wants to end its answer and something is still missing, and whether that counts
    /// as a check.
    async fn missing(&self, tools: &Tools, said: &str, bench: &mut Bench, turns: &[Turn], draft: &Mutex<Draft>) -> Result<Option<(String, bool)>> {
        // One reminder after a listing, never after a refusal or a request for clarification.
        if self.review && tools.iter().any(|t| t.spec().name == "read_file") && !bench.reminded && !said.trim_end().ends_with('?') && self.listed_only()?
            && !self.all.store.message(&self.answer)?.steps.iter().any(|s| s.state == StepState::Refused)
        {
            bench.reminded = true;
            return Ok(Some((format!("{LOOKED} No files were read. For this audit use read_file on relevant source and tests, then cite paths. If blocked, explain the limits. Do not edit or send anything."), true)));
        }
        if let Some(words) = threads::meanwhile(self, true)? {
            return Ok(Some((words, false)));
        }
        for t in tools {
            match t.missing(said).await {
                None => {}
                Some(Missing::Say(words)) => return Ok(Some((words, true))),
                Some(Missing::GoOn(words)) => return Ok(Some((words, false))),
                Some(Missing::Use(all)) => {
                    let calls: Vec<ToolCall> = all.into_iter().map(|inputs| ToolCall { id: new_id(), name: t.spec().name.into(), inputs: inputs.to_string() }).collect();
                    bench.steps += 1;
                    let results = self.use_tools(tools, &calls, bench.steps, turns, draft, &mut bench.desk).await?;
                    if !results.well {
                        let found: Vec<&str> = results.turns.iter().map(|t| t.text.as_str()).collect();
                        return Ok(Some((format!("{LOOKED} {}", found.join("\n\n")), true)));
                    }
                }
            }
        }
        // the plan has an end of its own
        Ok(self.watch(bench, draft).await?.map(|words| (words, bench.plan.is_none())))
    }

    /// Adds the tools that waited until now.
    fn more(&self, tools: &mut Tools, bench: &mut Bench) {
        if self.review { return; }
        let mut new: Tools = tools.iter().flat_map(|t| t.brings()).collect();
        new.retain(|n| tools.iter().all(|t| t.spec().name != n.spec().name));
        if !new.is_empty() {
            tools.extend(new);
            bench.hold.beside(bench.desk.route.memory, tools);
        }
    }

    /// Everything the model has to read for this question.
    pub fn read(&self, hold: &Hold, tools: &Tools) -> Result<Vec<Turn>> {
        let store = &self.all.store;
        store.hear(&self.answer, self.model.place == Place::Cloud, false)?;
        let answer = store.message(&self.answer)?;
        let told = answer.parent_id.as_ref().map(|id| store.message(id)).transpose()?.map_or(vec![], |q| q.told);
        let cloud = self.model.place == Place::Cloud;
        let hears = told.into_iter().filter(|n| !(cloud && n.local)).map(|n| n.chat_id);
        *self.hears.lock().unwrap() = hears.collect();
        let (mut turns, left) = prompt::turns(store, &answer, &self.model, hold.memory(), tools, self.review)?;
        let left_out = fit(&mut turns, hold.memory())?;
        store.set_running(&self.answer, left_out, left.files, left.facts)?;
        Ok(turns)
    }

    /// Receives one round of the answer.
    async fn listen(&self, request: &Request, draft: &Mutex<Draft>, tools: &Tools) -> Result<Ended> {
        // A model-created session is held by start_building until the answer ends.
        let preview = self.session.as_ref().is_some_and(|s| s.is_build()) || tools.iter().any(|t| t.began().is_some());
        let mut timing = super::timing::Timing::new(self, draft);
        let mut on = |p| held(draft).add(p);
        let answer = wire::stream(request, &mut on);
        tokio::pin!(answer);
        let mut show = tokio::time::interval(SHOW);
        let (mut saved, mut looked) = (Instant::now(), Instant::now());
        let end = loop {
            tokio::select! {
                r = &mut answer => break r,
                _ = show.tick() => {
                    let new = self.show(draft);
                    timing.publish(false);
                    self.show_call(draft, tools, new);
                    if preview { self.show_page(draft); }
                    if looked.elapsed() > LOOK {
                        looked = Instant::now();
                        if held(draft).in_circles() {
                            break Ok(Ended { cut_short: true, ..Ended::default() });
                        }
                        if held(draft).stuck() {
                            break Ok(Ended { stuck: true, ..Ended::default() });
                        }
                    }
                    // the thoughts of an answer with Max can be as long as a book
                    if saved.elapsed() > SAVE.max(Duration::from_millis(held(draft).thinking.len() as u64 / 200)) {
                        saved = Instant::now();
                        self.save(draft)?;
                    }
                }
            }
        };
        self.show(draft);
        end.map_err(|p| p.app(&self.model.source_name))
    }
}
