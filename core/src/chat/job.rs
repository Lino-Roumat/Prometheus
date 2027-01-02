//! One answer, from waiting for its turn to its last word. How it is written is in `rounds.rs`.

use super::draft::{held, js_len, Draft};
use super::rounds::Written;
use super::{gate, Answers};
use crate::agent::Session;
use crate::events::{Calling, Event, Phase};
use crate::models::{Model, Place, Route};
use crate::problem::{Problem, Result};
use crate::store::{Finish, NewAnswer, NewQuestion, State, ANSWERS, QUESTIONS};
use crate::tools::more::{waiting, Kit};
use crate::tools::{Deed, Next, Tools};
use crate::wire::{begun, half};
use crate::{build, cards, files, github, inside, skills, threads};
use serde_json::Value;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;

pub struct Job {
    pub review: bool,
    /// Optional per-turn workflows. Neither can be inherited from chat history.
    pub check_output: bool,
    pub compare: bool,
    pub all: Answers,
    pub chat: String,
    pub answer: String,
    pub model: Model,
    pub effort: String,
    /// How long it waited for the person, or for its turn at the model app. Neither is work.
    pub waited: Mutex<Duration>,
    pub provider_prepare_ms: AtomicU64,
    pub preparation_ms: AtomicU64,
    /// The other chats whose words are new to the model in its next round, for the screen.
    pub hears: Mutex<Vec<String>>,
    /// A folder was made for what this question asks for.
    pub begun: bool,
    /// The question asks for a game or an app, or for a change to it. Known once the tools are.
    pub build: Option<build::Build>,
    /// The work of this answer in the folder of its chat or project. A build that `start_building` began is not here.
    pub session: Option<Arc<Session>>,
}

/// The model app, ready and ours to use.
pub struct Desk {
    pub route: Route,
    pub key: Option<String>,
    /// None while a tool takes long, so that others can use the app.
    pub turn: Option<gate::Turn>,
}

enum Plan {
    Answer(Tools),
    Memory(&'static str, bool),
}

impl Job {
    pub fn phase(&self, phase: Phase) {
        let from = if phase == Phase::Reading { std::mem::take(&mut *self.hears.lock().unwrap()) } else { vec![] };
        let behind = {
            let mut all = self.all.running.lock().unwrap();
            let first = all.iter().find(|(id, r)| **id != self.chat && r.source == self.model.source && !matches!(r.phase, None | Some(Phase::Waiting)));
            let behind = first.map(|(id, _)| id.clone()).filter(|_| phase == Phase::Waiting);
            if let Some(me) = all.get_mut(&self.chat) {
                me.phase = Some(phase);
                me.behind = behind.clone();
                me.from = from.clone();
                me.calling = None;
            }
            behind
        };
        (self.all.tell)(Event::Phase { chat_id: self.chat.clone(), message_id: self.answer.clone(), phase, behind, from });
    }

    pub async fn run(mut self, stop: CancellationToken, draft: &Mutex<Draft>) {
        let started = Instant::now();
        // Background jobs must not appear to be working before they get their model turn.
        // Their first non-waiting phase comes from sit_down, after the coordinator finishes.
        if matches!(self.all.store.job_number(&self.answer), Ok(None)) {
            self.phase(Phase::Preparing);
        }
        let mut tools = vec![];
        let mut receipt = None;
        let offered = tokio::select! {
            biased;
            _ = stop.cancelled() => None,
            o = self.offered() => Some(o),
        };
        let end = match offered {
            None => None,
            Some(Err(p)) => Some(Err(p)),
            Some(Ok(Plan::Memory(text, changed))) => {
                held(draft).body = text.into();
                receipt = Some(changed);
                None
            }
            Some(Ok(Plan::Answer(offered))) => {
                self.preparation_ms.fetch_add(started.elapsed().as_millis() as u64, Ordering::Relaxed);
                tools = offered;
                tokio::select! {
                    biased;
                    _ = stop.cancelled() => None,
                    r = async { if self.compare { self.write_max(draft, tools.clone()).await } else { self.write(draft, tools.clone()).await } } => Some(r),
                }
            }
        };
        for t in &tools {
            t.ended(&self.answer).await;
        }
        // nothing was written into it. After an answer to a card the model goes on
        if self.begun && !matches!(&end, Some(Ok(w)) if w.next == Next::Anew) {
            if let Err(problem) = self.all.store.chat(&self.chat).and_then(|c| self.all.toolbox.agent.drop_empty(&c)) {
                (self.all.tell)(Event::Problem { problem });
            }
        }
        let (best, mut body, thinking, thinking_ms, usage) = {
            let mut d = held(draft);
            d.stop_thinking();
            (!d.best.trim().is_empty(), d.answer().to_string(), d.thinking.clone(), d.thinking_ms, d.usage.clone())
        };
        let (state, mut problem, written) = match end {
            None if receipt.is_some() => (State::Done, None, None),
            None => (if self.all.closing.load(Ordering::SeqCst) { State::Interrupted } else { State::Stopped }, None, None),
            // Max had an answer already when something went wrong
            Some(Err(_)) if best => (State::Done, Some(Problem::new("max_early")), None),
            Some(Err(p)) => (State::Failed, Some(p), None),
            Some(Ok(w)) if body.trim().is_empty() && w.next == Next::GoOn => (State::Failed, Some(Problem::new("empty_answer").app(&self.model.source_name)), None),
            Some(Ok(w)) => (State::Done, w.but.map(Problem::new), Some(w)),
        };
        if self.review {
            if let Ok(answer) = self.all.store.message(&self.answer) {
                if state == State::Done && problem.is_none() && !answer.steps.iter().any(super::review::read) {
                    problem = Some(Problem::new("github_unread"));
                }
                body.push_str(&super::review::report(&answer.steps));
            }
        }
        // what a round took is only known at its end, so an answer that broke off has no true count
        let usage = (state == State::Done).then_some(&usage);
        let worked = started.elapsed().saturating_sub(*self.waited.lock().unwrap());
        let finish = Finish { state, problem: problem.as_ref(), body: &body, thinking: &thinking, thinking_ms, total_ms: worked.as_millis() as i64, usage };
        if let Err(p) = self.all.store.finish(&self.answer, &finish) {
            (self.all.tell)(Event::Problem { problem: p });
        } else if state == State::Done && problem.is_none() {
            if receipt == Some(true) {
                (self.all.tell)(Event::Memory { chat_id: self.chat.clone(), message_id: self.answer.clone() });
            }
            match self.all.store.drop_earlier(&self.chat) {
                Ok(gone) => self.all.let_go(gone),
                Err(problem) => (self.all.tell)(Event::Problem { problem }),
            }
        }
        let written = match written {
            Some(w) if w.next == Next::Anew => {
                // the new answer needs the model app
                drop(w);
                if self.anew(&stop) {
                    return;
                }
                None
            }
            w => w,
        };
        self.all.running.lock().unwrap().remove(&self.chat);
        (self.all.tell)(Event::Finished { chat_id: self.chat.clone(), message_id: self.answer.clone() });
        self.all.share(&self.chat);
        // Never a cloud model: that would use up the person's free requests for something they did not ask.
        if let Some(Written { desk, .. }) = written.filter(|_| self.model.place == Place::Local) {
            let stop = CancellationToken::new();
            self.all.extras.lock().unwrap().insert(self.model.source.clone(), stop.clone());
            if !self.all.gate.someone_waits(&self.model.source) {
                tokio::select! {
                    _ = stop.cancelled() => {}
                    _ = async {
                        // The person often sends a follow-up immediately. Leave the last model prefix
                        // alone while they do; a waiting real answer cancels this grace period.
                        tokio::time::sleep(Duration::from_millis(750)).await;
                        self.name(&desk.route, desk.key.clone(), &body).await;
                        self.learn(&desk.route, desk.key.clone()).await
                    } => {}
                }
            }
        }
    }

    /// The person had their say, and the model goes on under it. False when it can't.
    fn anew(&self, stop: &CancellationToken) -> bool {
        // nothing else begins here between the two answers
        let _one = self.all.one.lock().unwrap_or_else(|e| e.into_inner());
        let web = self.all.store.chat(&self.chat).is_ok_and(|c| c.web);
        let new = NewAnswer { model: &self.model, effort: &self.effort, web };
        let id = match self.all.store.ask(&self.chat, &NewQuestion { written_by: Some(ANSWERS), ..NewQuestion::default() }, &new) {
            Ok(id) => id,
            Err(problem) => {
                (self.all.tell)(Event::Problem { problem });
                return false;
            }
        };
        (self.all.tell)(Event::Finished { chat_id: self.chat.clone(), message_id: self.answer.clone() });
        self.all.begin(self.chat.clone(), id, self.model.clone(), self.effort.clone());
        // Stop was pressed just as the answer ended
        if stop.is_cancelled() {
            self.all.stop(&self.chat);
        }
        (self.all.tell)(Event::Begun { chat_id: self.chat.clone() });
        true
    }

    /// Waits for a turn at the model app, and gets the model ready.
    pub async fn sit_down(&self) -> Result<Desk> {
        let hub = &self.all.hub;
        // the person waits for an answer of their own, not for each thread
        let job = self.all.store.job_number(&self.answer)?;
        let seat = self.model.seat();
        let turn = self.all.gate.enter(&self.model.source, &seat, hub.at_once(&self.model), job, || {
            if let Some(extras) = self.all.extras.lock().unwrap().get(&self.model.source) {
                extras.cancel();
            }
            self.phase(Phase::Waiting);
        });
        let since = Instant::now();
        let turn = turn.await;
        *self.waited.lock().unwrap() += since.elapsed();
        self.all.let_threads_go(&self.chat);
        self.phase(if self.model.place == Place::Local && !self.model.loaded { Phase::Loading } else { Phase::Preparing });
        let prepared = Instant::now();
        let (route, key) = hub.prepare(&self.model, || self.phase(Phase::Opening)).await?;
        self.provider_prepare_ms.fetch_add(prepared.elapsed().as_millis() as u64, Ordering::Relaxed);
        Ok(Desk { route, key, turn: Some(turn) })
    }

    async fn offered(&mut self) -> Result<Plan> {
        let history = self.all.store.history(&self.answer, self.model.place == Place::Cloud)?;
        let chat = self.all.store.chat(&self.chat)?;
        self.review = super::review::requested(&history, chat.project_id.is_some());
        let command = build::command(&history);
        self.check_output = !self.review && command == Some("/check");
        self.compare = !self.review && command == Some("/compare") && self.is_max();
        self.build = build::asked(&history, false).filter(|_| !self.review);
        let direct = history.last().filter(|q| !self.review && self.model.place == Place::Local
            && q.is_from_person() && !q.copied && q.files.is_empty() && q.skill.is_none());
        if let Some((q, forget)) = direct.and_then(|q| super::after::request(&q.body).map(|forget| (q, forget))) {
            let (text, changed) = self.explicit(q, &chat, forget).await?;
            return Ok(Plan::Memory(text, changed));
        }
        if !self.model.tools || self.all.no_tools.lock().unwrap().contains(&self.model.key) {
            return Ok(Plan::Answer(vec![]));
        }
        if !self.review {
            self.begun = build::prepare(&self.all, &chat, &self.model, &history)?;
        }
        let (mut tools, github, session) = self.all.toolbox.offered(&chat, &self.model)?;
        if self.build.is_some() && session.as_ref().is_some_and(|s| s.is_there()) {
            self.build = build::asked(&history, true);
        }
        self.session = session;
        let files = files::offered(&self.all, &chat, &self.model, self.review).await?;
        tools.extend(threads::searching(&self.all, &chat, &self.model)?);
        tools.extend(threads::ask::offered(&self.all, &chat, &self.model, &history)?);
        if self.review {
            tools.extend(github.into_iter().chain(files));
            tools.retain(|t| super::review::allowed(t.spec().name));
            tools.extend(self.skills(&tools, &history)?);
            tools.retain(|t| super::review::allowed(t.spec().name));
            return Ok(Plan::Answer(tools));
        }
        let cards = cards::offered(&self.all, &self.answer)?;
        let task = self.all.store.task_of(&self.answer)?;
        if task.as_ref().is_some_and(|q| q.written_by.as_deref() == Some(QUESTIONS)) {
            // it only decides something for its threads
            tools.extend(cards.into_iter().chain(files));
            tools.retain(|t| t.deed() == Deed::Looked);
            return Ok(Plan::Answer(tools));
        }
        tools.extend(threads::telling(&self.all, &chat, &self.model, &history)?);
        let threads = threads::offered(&self.all, &chat, &self.model, &self.effort, &history)?;
        let inside = inside::offered(&self.all, &chat, &self.model, &self.effort, &history)?;
        if self.is_max() && !self.compare && !tools.is_empty() {
            tools.push(Arc::new(crate::tools::Calculate));
        }
        let folder = tools.iter().any(|t| t.writes_files());
        if !folder {
            tools.extend(build::Start::offered(&self.all, &chat, &self.model, &history)?);
        }
        // Use the compact directory for ordinary local chats too. No intent router: the model chooses when to expand.
        let compact = self.model.place == Place::Local && task.as_ref().is_some_and(|q| q.written_by.is_none());
        if self.compare || (!compact && !folder && self.build.is_none()) {
            tools.extend([github, cards, files, threads, inside].into_iter().flatten());
            tools.extend(self.skills(&tools, &history)?);
            return Ok(Plan::Answer(tools));
        }
        // Ordinary project chats need the thread tool's approval policy and named-chat
        // disambiguation on the first request. Keep this small schema immediately visible.
        // Folder/build chats retain the pre-existing lazy thread group.
        let threads = if !folder && self.build.is_none() {
            tools.extend(threads);
            vec![]
        } else {
            threads
        };
        let (quiz, ask): (Tools, Tools) = cards.into_iter().partition(|t| t.spec().name == cards::QUIZ);
        // Keep groups used in the transcript available for providers that validate historic tool calls.
        // Unused groups remain compact and discoverable.
        let used = history.iter().flat_map(|m| &m.steps).map(|s| s.tool.clone()).collect();
        tools.extend(ask.into_iter().chain(files));
        let kits = vec![
            Kit { name: "github", about: github::about(&github), tools: github },
            Kit { name: threads::KIT, about: threads::ABOUT, tools: threads },
            Kit { name: "prometheus", about: inside::ABOUT, tools: inside },
            Kit { name: "quiz", about: cards::ABOUT, tools: quiz },
        ];
        tools.extend(waiting(kits, &used));
        tools.extend(self.skills(&tools, &history)?);
        Ok(Plan::Answer(tools))
    }

    fn skills(&self, tools: &Tools, history: &[crate::store::Message]) -> Result<Tools> {
        skills::offered(&self.all.store, &self.all.store.message(&self.answer)?, &self.model, tools, history)
    }

    pub fn save(&self, draft: &Mutex<Draft>) -> Result<()> {
        let (body, thinking) = { let d = held(draft); (d.answer().to_string(), d.thinking.clone()) };
        self.all.store.save_progress(&self.answer, &body, &thinking)
    }

    /// Sends the screen what is new since last time. False when nothing is.
    pub fn show(&self, draft: &Mutex<Draft>) -> bool {
        let mut d = held(draft);
        let (b, t) = d.shown;
        if d.body.len() == b && d.thinking.len() == t {
            return false;
        }
        let (body, thinking): (String, String) = (d.body[b..].into(), d.thinking[t..].into());
        let (body_at, thinking_at) = d.shown_js;
        d.shown = (d.body.len(), d.thinking.len());
        d.shown_js = (body_at + js_len(&body), thinking_at + js_len(&thinking));
        let thinking_ms = d.thinking_ms;
        drop(d);
        // it writes now, so it has read them
        if let Some(me) = self.all.running.lock().unwrap().get_mut(&self.chat) {
            me.from.clear();
        }
        (self.all.tell)(Event::Words {
            chat_id: self.chat.clone(),
            message_id: self.answer.clone(),
            body_at,
            body,
            thinking_at,
            thinking,
            thinking_ms,
        });
        true
    }

    /// Shows the page of a build while the model writes it into its file.
    pub fn show_page(&self, draft: &Mutex<Draft>, tools: &Tools) {
        // A workspace created mid-answer belongs to start_building until the answer ends.
        if !self.session.as_ref().is_some_and(|s| s.is_build()) && !tools.iter().any(|t| t.began().is_some()) {
            return;
        }
        let mut d = held(draft);
        if d.calling.as_ref().is_none_or(|(tool, _)| tool != "write_file") {
            return;
        }
        let Some((before, text)) = half(&d.inputs, "text") else { return };
        let Some(path) = before["path"].as_str().map(|p| p.trim_start_matches("./").replace('\\', "/")) else { return };
        // the rest of a page that was begun has no beginning of its own
        let begins = text.trim_start().get(..5).is_some_and(|b| ["<!doc", "<html"].iter().any(|w| b.eq_ignore_ascii_case(w)));
        if !begins || !(path.ends_with(".html") || path.ends_with(".htm")) {
            return;
        }
        let known = d.page.as_ref().filter(|(p, t)| *p == path && text.starts_with(t.as_str())).map_or("", |(_, t)| t.as_str());
        if known.len() == text.len() {
            return;
        }
        let (at, new) = (js_len(known), text[known.len()..].to_string());
        d.page = Some((path.clone(), text));
        drop(d);
        (self.all.tell)(Event::Page { chat_id: self.chat.clone(), message_id: self.answer.clone(), path, at, text: new });
    }

    /// Tells the screen what the model asks for while it still writes that down. After new words the screen takes the
    /// model to be writing again, so then it hears it once more.
    pub fn show_call(&self, draft: &Mutex<Draft>, tools: &Tools, words: bool) {
        let writes = {
            let mut d = held(draft);
            if std::mem::replace(&mut d.calling_shown, true) && !words {
                return;
            }
            d.calling.clone()
        };
        let calling = writes.map(|(tool, inputs)| {
            let shown = tools.iter().find(|t| t.spec().name == tool).map_or(Value::Null, |t| t.starting(&begun(&inputs)));
            Calling { tool, shown }
        });
        if let Some(me) = self.all.running.lock().unwrap().get_mut(&self.chat) {
            if me.calling == calling && !words {
                return;
            }
            me.calling = calling.clone();
        }
        if let Some(calling) = calling {
            (self.all.tell)(Event::Calling { chat_id: self.chat.clone(), message_id: self.answer.clone(), calling });
        }
    }
}
