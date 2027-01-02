//! What Prometheus remembers, told to the model with each question. The one place that decides
//! whether a model may know it: a cloud model only when the person allowed that.

use super::fit::tokens;
use crate::models::{Model, Place};
use crate::problem::Result;
use crate::store::{Kind, Memory, Store};
use crate::tools::Tools;

const SAVES: &str = "\n\nPrometheus checks for lasting facts after your answer. Never claim to have saved or forgotten anything. Only the app can confirm a memory change.";
const CANNOT_SAVE: &str = "\n\nYou cannot save anything to memory in this chat. If the person asks you to remember something for other chats, say that Prometheus only saves it in chats with local models, or by hand on its Memory page.";

/// The same for a model that can do it with a tool, see `inside/add.rs`.
const ASK_TO_SAVE: &str = "\n\nNothing is saved to memory by itself in this chat. Only when the person asks you to remember something for other chats, save it with add_to_prometheus. Only confirm a save or removal after the tool reports success.";

/// Adds the facts to the instructions. Returns how many did not fit.
pub fn add(system: &mut String, store: &Store, project_id: Option<&str>, model: &Model, memory: Option<u64>, tools: &Tools, topic: &str) -> Result<i64> {
    if !store.memory_on()? {
        return Ok(0);
    }
    let cloud = model.place == Place::Cloud;
    let mut left = 0;
    if !cloud || store.memory_in_cloud()? {
        // facts are short, so this holds a hundred or more, and the conversation keeps its room
        let room = memory.map_or(2000, |m| (m / 8).min(2000));
        let facts = store.facts_for(project_id)?;
        let all = facts.len();
        let can_lookup = !cloud && tools.iter().flat_map(|t| t.available_names()).any(|n| n == "look_in_prometheus");
        let kept = if can_lookup { compact(facts, topic, room) } else { relevant(facts, topic, room) };
        left = (all - kept.len()) as i64;
        system.push_str(&list(&kept));
        if can_lookup && left > 0 {
            system.push_str("\n\nMore saved facts are available. When relevant, use look_in_prometheus with what: memory and words to search them; only look when the answer needs information not already given.");
        }
    }
    let can = tools.iter().any(|t| t.spec().name == crate::inside::ADD);
    system.push_str(if !cloud { SAVES } else if can { ASK_TO_SAVE } else { CANNOT_SAVE });
    Ok(left)
}

// Rank before applying the existing budget. Preserve order on ties and
// restore chronological order in the prompt so newer corrections come last.
fn relevant(mut facts: Vec<Memory>, topic: &str, room: u64) -> Vec<Memory> {
    let words = |s: &str| s.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() > 2).map(str::to_lowercase)
        .filter(|w| !matches!(w.as_str(), "the" | "what" | "for" | "you" | "and" | "how" | "are" | "can" | "with" | "les" | "des" | "une" | "pour"))
        .collect::<std::collections::HashSet<_>>();
    let query = words(topic);
    if query.is_empty() || facts.iter().map(|m| tokens(&m.text)).sum::<u64>() <= room {
        return newest_that_fit(facts, room);
    }
    let order: std::collections::HashMap<_, _> = facts.iter().enumerate().map(|(i, m)| (m.id.clone(), i)).collect();
    facts.sort_by_cached_key(|m| std::cmp::Reverse(words(&m.text).intersection(&query).count() + usize::from(m.kind == Kind::Answers)));
    let mut kept = newest_that_fit(facts, room);
    kept.sort_by_key(|m| order[&m.id]);
    kept
}


/// Explicitly managed memories and lasting answer preferences keep their old
/// budget and priority. A small corpus is safe to include, but a large set of
/// learned facts competes for a deliberately smaller budget. The omitted facts
/// remain accessible through the scoped lookup tool. No facts are changed.
fn compact(facts: Vec<Memory>, topic: &str, room: u64) -> Vec<Memory> {
    const LEARNED: u64 = 384;
    const BASELINE: u64 = 80;
    let pinned = |m: &Memory| m.by_person || m.kind == Kind::Answers;
    let order: std::collections::HashMap<_, _> = facts.iter().enumerate().map(|(i, m)| (m.id.clone(), i)).collect();
    let (mut fixed, flexible): (Vec<_>, Vec<_>) = facts.into_iter().partition(pinned);
    fixed.sort_by_key(|m| m.kind != Kind::Answers);
    let mut kept = newest_that_fit(fixed, room);
    let left = room.saturating_sub(kept.iter().map(|m| tokens(&m.text)).sum::<u64>()).min(LEARNED);
    if flexible.iter().map(|m| tokens(&m.text)).sum::<u64>() <= left {
        kept.extend(flexible);
    } else {
        let query = super::parts::query_terms(topic);
        let score = |m: &Memory| super::parts::query_terms(&m.text).iter().filter(|w| query.contains(w)).count();
        let mut matched: Vec<_> = flexible.iter().filter(|m| score(m) > 0).cloned().collect();
        matched.sort_by_cached_key(|m| std::cmp::Reverse(score(m)));
        let matched = newest_that_fit(matched, left);
        let unused = left.saturating_sub(matched.iter().map(|m| tokens(&m.text)).sum::<u64>());
        // A little recent context helps pronouns and references with no literal match.
        kept.extend(matched);
        kept.extend(newest_that_fit(flexible.into_iter().filter(|m| score(m) == 0).collect(), unused.min(BASELINE)));
    }
    kept.sort_by_key(|m| order[&m.id]);
    kept
}

pub fn newest_that_fit(mut facts: Vec<Memory>, room: u64) -> Vec<Memory> {
    let mut used = 0;
    facts.retain(|m| {
        let cost = tokens(&m.text);
        if cost > room - used {
            return false;
        }
        used += cost;
        true
    });
    facts
}

fn list(facts: &[Memory]) -> String {
    let mut out = String::new();
    for (kind, title) in [(Kind::You, "About the person"), (Kind::Answers, "How the person likes answers"), (Kind::Project, "About this project")] {
        // oldest first, so a new fact leaves the words before it as they were
        let lines: String = facts.iter().rev().filter(|m| m.kind == kind).map(|m| format!("\n- {}", m.text)).collect();
        if !lines.is_empty() {
            out.push_str(&format!("\n\n{title}:{lines}"));
        }
    }
    if out.is_empty() {
        return out;
    }
    format!("\n\nThis is what you remember from earlier chats. \"You\" in these lines means the person you are talking to, not yourself. Use it where it helps, and don't bring it up without a reason.{out}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fact(n: usize, kind: Kind) -> Memory {
        Memory { id: n.to_string(), kind, project_id: None, text: format!("Fact number {n} is here."), chat_id: None, by_person: true, learned_at: 0 }
    }

    #[test]
    fn an_older_match_can_beat_newer_unrelated_facts() {
        let mut old = fact(1, Kind::Project);
        old.text = "Orchid prefers shade".into();
        let other = fact(2, Kind::Project);
        let picked = relevant(vec![other, old.clone()], "Where should the ORCHID go?", tokens(&old.text));
        assert_eq!(picked, [old]);
    }


    #[test]
    fn compact_memory_retains_preferences_and_old_matches_without_filling_with_noise() {
        let mut facts: Vec<_> = (0..100).map(|id| {
            let mut m = fact(id, Kind::You);
            m.by_person = false;
            m.text = format!("You own unrelated vessel number {id}.");
            m
        }).rev().collect();
        let mut preferred = fact(101, Kind::Answers);
        preferred.by_person = false;
        preferred.text = "Keep replies brief.".into();
        let mut explicit = fact(102, Kind::Project);
        explicit.text = "Use metric units.".into();
        let mut relevant = fact(103, Kind::Project);
        relevant.by_person = false;
        relevant.text = "Orchid prefers shade.".into();
        facts.extend([preferred.clone(), explicit.clone(), relevant.clone()]);
        let kept = compact(facts, "What light does the orchid need?", 2000);
        assert!(kept.contains(&preferred) && kept.contains(&explicit) && kept.contains(&relevant));
        assert!(kept.len() < 15);
    }

    #[test]
    fn a_large_fact_does_not_hide_smaller_ones() {
        let small = fact(1, Kind::Project);
        let mut big = fact(2, Kind::You);
        big.text = "wide ".repeat(100);
        let cost = tokens(&small.text);
        assert_eq!(newest_that_fit(vec![big.clone(), small.clone()], cost).as_slice(), std::slice::from_ref(&small));
        assert_eq!(newest_that_fit(vec![fact(3, Kind::You), big, small.clone()], cost * 2), [fact(3, Kind::You), small]);
        assert!(newest_that_fit(vec![fact(1, Kind::You)], 0).is_empty());
    }

    #[test]
    fn the_newest_are_kept_and_listed_by_kind() {
        let facts = vec![fact(3, Kind::Answers), fact(2, Kind::You), fact(1, Kind::You)];
        assert_eq!(newest_that_fit(facts.clone(), 1000).len(), 3);
        assert_eq!(newest_that_fit(facts.clone(), 25), facts[..2]);
        let text = list(&facts);
        assert!(text.contains("About the person:\n- Fact number 1 is here.\n- Fact number 2 is here.\n\nHow the person likes answers:\n- Fact number 3"), "{text}");
        assert_eq!(list(&[]), "");
    }
}
