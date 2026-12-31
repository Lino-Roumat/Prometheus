//! What was said in the other conversations of a project and fits some words. A model gets a few lines of it, never a
//! whole conversation, and only when it asks with the tool in `search.rs`.

use super::telling::{gist, query, terms, weights, Part, Reading};
use super::told;
use crate::chat::looks_secret;
use crate::problem::Result;
use crate::store::{Said, Scope, Store};
use std::collections::HashSet;

/// So many passages, each of so many letters.
const PASSAGES: usize = 8;
const LETTERS: usize = 600;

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

/// What fits these words best, in all conversations or only in one. Newest first, so that what was decided last comes
/// before what it changed.
pub(super) fn asked(store: &Store, scope: &Scope, words: &str, only: Option<&str>) -> Result<Vec<Passage>> {
    let terms = &terms(words);
    if terms.is_empty() {
        return Ok(vec![]);
    }
    let (all, mut found) = store.said_elsewhere(scope, &query(terms))?;
    let weights = weights(terms, found.iter().map(|s| s.body.as_str()), all);
    // a branch has the words of the chat it came from too
    let mut seen = HashSet::new();
    found.sort_by_key(|s| s.message != s.origin);
    found.retain(|s| only.is_none_or(|chat| s.chat == chat) && seen.insert(s.origin.clone()));
    let mut fitting: Vec<(f64, Passage)> = vec![];
    for said in found {
        let reading = Reading { terms, weights: &weights, title: if said.title.starts_with(told::MAIN) { "" } else { &said.title }, letters: LETTERS };
        let Some(Part { at, share, topic, question }) = reading.best(&said.body) else { continue };
        // an answer there goes on and on about it
        let topic = topic.filter(|_| said.by_person).map_or(0.0, |t| TOPIC + t / 2.0);
        if looks_secret(&said.body[at.clone()]) {
            continue;
        }
        let worth = share.max(topic) * if question { QUESTION } else { 1.0 } * if said.by_person { 1.0 } else { ANSWERED };
        fitting.push((worth, Passage { said, at }));
    }
    let best = fitting.iter().map(|(w, _)| *w).fold(0.0, f64::max);
    fitting.retain(|(w, _)| *w >= best * NEAR);
    // of those that fit about as well, the newest
    let about = |w: f64| (w * 10.0).round() as i64;
    fitting.sort_by(|(a, x), (b, y)| about(*b).cmp(&about(*a)).then(y.said.at.cmp(&x.said.at)));
    let mut out: Vec<Passage> = vec![];
    let mut told: Vec<Vec<String>> = vec![];
    for (_, p) in fitting {
        let words = gist(&p.said.body[p.at.clone()]);
        if told.contains(&words) {
            continue;
        }
        told.push(words);
        out.push(p);
        if out.len() == PASSAGES {
            break;
        }
    }
    out.sort_by_key(|p| std::cmp::Reverse(p.said.at));
    Ok(out)
}
