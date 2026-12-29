//! What was said in the other conversations of a project and fits a question. A model gets a few lines of it, never
//! a whole conversation: before each answer by itself, and more when it asks with the tool in `search.rs`.

use super::told;
use super::telling::{gist, holds, query, terms, weights, Part, Reading, Term};
use crate::chat::{looks_secret, review, tokens};
use crate::models::{Model, Place};
use crate::problem::Result;
use crate::store::{Chat, Message, Said, Scope, Spot, Store, JOB, QUESTIONS};
use std::collections::HashSet;

/// What goes along with a question by itself: so many passages, each of so many letters.
const PASSAGES: usize = 3;
const LETTERS: usize = 320;
/// The same when a model asks for more.
const ASKED: usize = 8;
const ASKED_LETTERS: usize = 600;

/// How much of what a question is about has to be in a passage. In a long question that is a few of its words.
const ENOUGH: f64 = 0.4;
const SOME: (usize, f64) = (3, 0.2);
/// Passages that fit much less than the best one are left out.
const NEAR: f64 = 0.6;
/// What something is worth that was only said in a conversation about it.
const TOPIC: f64 = 0.3;
/// The person knows best what was decided. A model may only have repeated the question.
const ANSWERED: f64 = 0.8;
const QUESTION: f64 = 0.6;

/// Some words of another conversation.
pub struct Passage {
    pub said: Said,
    pub at: std::ops::Range<usize>,
}

impl Passage {
    pub fn spot(&self) -> Spot {
        Spot { message: self.said.message.clone(), from: self.at.start, to: self.at.end }
    }

    /// In one line, with dots where words are missing.
    pub fn words(&self) -> String {
        let body = &self.said.body;
        let words = body[self.at.clone()].split_whitespace().collect::<Vec<_>>().join(" ");
        let ended = |c: char| c.is_whitespace() || matches!(c, '.' | '!' | '?' | '…' | '。' | '！' | '？' | '"' | '*' | '_' | ')' | '`');
        let before = if body[..self.at.start].chars().next_back().is_none_or(ended) { "" } else { "…" };
        let after = if words.ends_with(ended) || body[self.at.end..].chars().next().is_none_or(|c| c == '\n') { "" } else { "…" };
        format!("{before}{words}{after}")
    }
}

/// How a search goes.
struct Way {
    passages: usize,
    letters: usize,
    /// Only what fits well. Without it, the best there is.
    sure: bool,
}

/// The best passages, newest first, so that what was decided last comes before what it changed. `but` are messages that
/// don't count, and `known` passages that need not be told again.
fn search(store: &Store, scope: &Scope, terms: &[Term], way: &Way, but: impl Fn(&Said) -> bool, known: impl Fn(&Passage) -> bool) -> Result<Vec<Passage>> {
    if terms.is_empty() {
        return Ok(vec![]);
    }
    let (all, mut found) = store.said_elsewhere(scope, &query(terms))?;
    let weights = weights(terms, found.iter().map(|s| s.body.as_str()), all);
    // a branch has the words of the chat it came from too
    let mut seen = HashSet::new();
    found.sort_by_key(|s| s.message != s.origin);
    found.retain(|s| !but(s) && seen.insert(s.origin.clone()));
    let mut fitting: Vec<(f64, Passage)> = vec![];
    for said in found {
        let reading = Reading { terms, weights: &weights, title: if said.title.starts_with(told::MAIN) { "" } else { &said.title }, letters: way.letters };
        let Some(Part { at, share, topic, terms: count, question }) = reading.best(&said.body) else { continue };
        // an answer there goes on and on about it
        let topic = topic.filter(|_| said.by_person).map_or(0.0, |t| TOPIC + t / 2.0);
        let enough = topic > 0.0 || share >= ENOUGH || count >= SOME.0 && share >= SOME.1;
        if way.sure && !enough || looks_secret(&said.body[at.clone()]) {
            continue;
        }
        let worth = share.max(topic) * if question { QUESTION } else { 1.0 } * if said.by_person { 1.0 } else { ANSWERED };
        fitting.push((worth, Passage { said, at }));
    }
    let best = fitting.iter().map(|(w, _)| *w).fold(0.0, f64::max);
    fitting.retain(|(w, p)| *w >= best * NEAR && !known(p));
    // of those that fit about as well, the newest
    let about = |w: f64| (w * 10.0).round() as i64;
    fitting.sort_by(|(a, x), (b, y)| about(*b).cmp(&about(*a)).then(y.said.at.cmp(&x.said.at)));
    let mut out: Vec<Passage> = vec![];
    let mut answers = 0;
    let by_person = fitting.iter().any(|(_, p)| p.said.by_person);
    let mut told: Vec<Vec<String>> = vec![];
    for (_, p) in fitting {
        // the same question asked in many chats must not push out what the person said once
        answers += usize::from(!p.said.by_person);
        let words = gist(&p.said.body[p.at.clone()]);
        if way.sure && !p.said.by_person && by_person && answers > 1 || told.contains(&words) {
            continue;
        }
        told.push(words);
        out.push(p);
        if out.len() == way.passages {
            break;
        }
    }
    out.sort_by_key(|p| std::cmp::Reverse(p.said.at));
    Ok(out)
}

/// A repair or a change of something that is open beside the chat. `withParts` in `src/panel/pointed.ts` says which one
/// it is, so there is nothing to look for, and an error has the same words in every chat.
fn pointed(question: &str) -> bool {
    question.lines().any(|l| l.starts_with("```") && l.trim_start_matches('`').starts_with("part "))
}

/// Looks for what fits the question of this answer, before the model reads it, and keeps where that is.
pub(crate) fn before(store: &Store, chat: &Chat, answer: &str, history: &[Message], model: &Model) -> Result<()> {
    let Some(project) = chat.project_id.as_deref() else { return Ok(()) };
    let Some(question) = history.last().filter(|q| q.is_from_person() || [Some(JOB), Some(QUESTIONS)].contains(&q.written_by.as_deref())) else { return Ok(()) };
    if !store.looks_across()? || review::continuation(&question.body) || pointed(&question.body) {
        return Ok(());
    }
    let online = model.place == Place::Cloud;
    let mut about = terms(&question.body);
    if about.len() == 1 {
        // a short "and the other one?" only makes sense with the question before it
        let earlier = history[..history.len() - 1].iter().rfind(|q| q.is_from_person());
        about.extend(earlier.map(|q| terms(&q.body)).unwrap_or_default().into_iter().filter(|t| *t != about[0]).collect::<Vec<_>>());
    }
    // what went along with an earlier question is still there, as long as that is
    let room = model.memory.map_or(u64::MAX, |m| m / 2);
    let mut taken = 0;
    let still = history.iter().rev().take_while(|m| {
        taken += tokens(&m.body);
        taken < room
    });
    let given: Vec<&Spot> = still.flat_map(|m| &m.spots).collect();
    let scope = Scope { project, but: &chat.id, online };
    if let Some(spots) = super::decisions::select(store, &scope, history, &given, PASSAGES)? {
        return store.set_found(answer, &spots);
    }
    let told = |p: &Passage| given.iter().any(|s| s.message == p.said.message && s.from < p.at.end && p.at.start < s.to);
    // When this chat spoke of the same itself, that counts. Two chats that do the same kind of work use the same words,
    // and the facts of one are wrong in the other. Only what the person said elsewhere since then may change it.
    let mut own: Vec<Option<i64>> = vec![None; about.len()];
    for m in &history[..history.len() - 1] {
        holds(&about, &m.body).into_iter().zip(&mut own).filter(|(has, _)| *has).for_each(|(_, at)| *at = Some(m.created_at));
    }
    let here = |p: &Passage| {
        let has = holds(&about, &p.said.body[p.at.clone()]);
        has.contains(&true) && has.iter().zip(&own).filter(|(has, _)| **has).all(|(_, at)| at.is_some_and(|at| !p.said.by_person || at > p.said.at))
    };
    let known = |p: &Passage| told(p) || here(p);
    // a job comes with what the person said to the chat that gave it
    let said = |s: &Said| question.said.iter().any(|t| t.trim() == s.body.trim());
    let found = search(store, &scope, &about, &Way { passages: PASSAGES, letters: LETTERS, sure: true }, said, known)?;
    store.set_found(answer, &found.iter().map(Passage::spot).collect::<Vec<_>>())
}

/// What went along with a question, once more: without what was deleted or may not go to this model.
pub(crate) fn again(store: &Store, spots: &[Spot], project: &str, online: bool) -> Result<Vec<Passage>> {
    let mut out = vec![];
    for s in spots {
        if let Some(said) = store.said_at(s, project, online)?.filter(|m| m.body.get(s.from..s.to).is_some()) {
            out.push(Passage { said, at: s.from..s.to });
        }
    }
    Ok(out)
}

/// What a model asked for, in all conversations or only in one.
pub(super) fn asked(store: &Store, scope: &Scope, words: &str, only: Option<&str>) -> Result<Vec<Passage>> {
    search(store, scope, &terms(words), &Way { passages: ASKED, letters: ASKED_LETTERS, sure: false }, |s| only.is_some_and(|chat| s.chat != chat), |_| false)
}
