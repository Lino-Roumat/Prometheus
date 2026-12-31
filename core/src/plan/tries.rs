//! Going through the points in the page itself, each in a page that was just opened, so that none spoils the next. What
//! is measured is decided in `core/src/eyes/prove.js`.

use super::open;
use super::points::{Is, Saw};
use crate::events::Tell;
use crate::eyes::{Page, Pages, Tried};
use crate::preview::Beside;
use regex::Regex;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::LazyLock;

/// What a check has to say about itself, in letters.
const WHAT: usize = 140;

/// What a page is that gets gone through.
#[derive(Clone)]
pub struct Made {
    pub name: String,
    pub html: String,
    /// The folder it lies in, when it has one.
    pub folder: Option<PathBuf>,
    /// All of its code, for whoever writes the checks.
    pub code: String,
    /// How it is changed, for whoever repairs it.
    pub how: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Proof {
    ok: Option<bool>,
    before: String,
    after: String,
    now: Option<Value>,
    broke: Option<String>,
    at: String,
    shows: String,
}

/// How a check came out.
pub struct Came {
    pub saw: Saw,
    /// It broke off, so it says nothing about the page.
    pub broke: bool,
    /// What stood on the page then.
    pub shows: String,
}

/// What a check calls itself.
fn named(code: &str) -> String {
    static WHAT_IT_IS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bwhat["']?\s*:\s*(?:'((?:[^'\\]|\\.)*)'|"((?:[^"\\]|\\.)*)"|`([^`]*)`)"#).unwrap());
    let found = WHAT_IT_IS.captures(code).and_then(|c| c.get(1).or(c.get(2)).or(c.get(3)).map(|m| m.as_str().replace("\\'", "'").replace("\\\"", "\"")));
    found.unwrap_or_default().chars().take(WHAT).collect()
}

/// The check that was written in the place of this one. Some models write all of them again, also those that were fine.
pub fn instead(again: &mut Vec<(usize, String)>, point: usize, checks: &[String], at: usize) -> Option<String> {
    let others: Vec<String> = checks.iter().enumerate().filter(|(n, _)| *n != at).map(|(_, c)| named(c)).collect();
    let own = named(&checks[at]);
    let found = again.iter().position(|(p, c)| *p == point && named(c) == own).or_else(|| again.iter().position(|(p, c)| *p == point && !others.contains(&named(c))))?;
    Some(again.remove(found).1)
}

fn script(code: &str, now: Option<&Value>) -> String {
    // a "<" in what was read must not end the script it stands in
    let now = now.map(|v| v.to_string().replace('<', "\\u003c")).unwrap_or("undefined".into());
    format!("return await prove(\n{code}\n, {now})")
}

fn proof(t: &Tried) -> Proof {
    let broke = |why: &str| Proof { broke: Some(why.into()), ..Proof::default() };
    match (&t.returned, &t.broke) {
        (_, Some(b)) => broke(b),
        (Some(said), _) => serde_json::from_str(said).unwrap_or_else(|_| broke("It gave nothing back.")),
        _ => broke(t.trouble.first().map_or("It gave nothing back.", String::as_str)),
    }
}

/// Once more when it did not come out as it should, because a game is full of luck. What nothing does stays so.
pub async fn twice(pages: &Pages, tell: &Tell, made: &Made, code: &str) -> Option<Came> {
    let first = run(pages, tell, made, code).await?;
    if first.saw.is == Is::Works {
        return Some(first);
    }
    let second = run(pages, tell, made, code).await?;
    Some(if second.saw.is == Is::Works || first.broke { second } else { first })
}

/// None when no screen could open the page.
async fn run(pages: &Pages, tell: &Tell, made: &Made, code: &str) -> Option<Came> {
    let page = |now: Option<&Value>| Page {
        html: open::page_run(&made.html),
        beside: made.folder.as_ref().map(|root| Beside { root: root.clone(), page: made.name.clone(), open: true }),
        script: Some(script(code, now)),
    };
    let first = pages.check(tell, page(None), BTreeMap::new()).await?;
    let (mut p, mut trouble) = (proof(&first), first.trouble);
    if let (None, Some(now)) = (&p.broke, p.now.take()) {
        let second = pages.check(tell, page(Some(&now)), first.kept).await?;
        p = proof(&second);
        trouble.extend(second.trouble);
    }
    let shows = p.shows;
    let note = p.broke.map(|b| if p.at.is_empty() { b } else { format!("{} ({})", b, p.at) });
    let broke = note.is_some();
    let is = match p.ok { _ if broke => Is::Unclear, Some(true) => Is::Works, _ => Is::Broken };
    let wrong = trouble.into_iter().next();
    let note = match (note, wrong) {
        // what the page itself complained about is why it never got that far
        (Some(n), Some(w)) if !n.contains(&w) => Some(format!("{n}. Meanwhile this went wrong: {w}")),
        (Some(n), _) => Some(n),
        (None, w) => w.filter(|_| is == Is::Broken),
    };
    Some(Came { saw: Saw { what: named(code), is, before: p.before, after: p.after, note }, broke, shows })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_says_what_it_is_about() {
        assert_eq!(named("check({ point: 1, what: 'The enemy\\'s health', read"), "The enemy's health");
        assert_eq!((named("check({ \"what\": \"A `potion`\" })"), named("check({})")), ("A `potion`".into(), String::new()));
    }

    #[test]
    fn a_check_written_again_takes_the_place_of_its_own() {
        let check = |what: &str, code: &str| format!("check({{ what: '{what}', {code} }})");
        let checks = [check("it is played", "1"), check("it is shuffled", "2")];
        let mut again = vec![(0, check("it is played", "3")), (0, check("it is shuffled", "4")), (1, check("other", "5"))];
        assert_eq!(instead(&mut again, 0, &checks, 1), Some(check("it is shuffled", "4")));
        // only the other one is left, which was fine
        assert_eq!(instead(&mut again, 0, &checks, 1), None);
        again.push((0, check("it is mixed", "6")));
        assert_eq!(instead(&mut again, 0, &checks, 1), Some(check("it is mixed", "6")));
    }

    #[test]
    fn what_was_read_can_not_end_the_script() {
        let code = script("check({})", Some(&serde_json::json!("</script>")));
        assert!(!code.contains('<') && code.starts_with("return await prove(\ncheck({})\n, \""), "{code}");
        assert!(script("x", None).ends_with(", undefined)"));
    }

    #[test]
    fn what_a_screen_found_is_understood() {
        let back = |returned: Option<&str>, broke: Option<&str>| proof(&Tried { returned: returned.map(String::from), broke: broke.map(String::from), ..Tried::default() });
        assert_eq!(back(Some("{\"ok\":false,\"before\":\"3\",\"after\":\"3\"}"), None).ok, Some(false));
        assert_eq!(back(Some("nothing"), None).broke.as_deref(), Some("It gave nothing back."));
        assert_eq!(back(None, Some("Unexpected token")).broke.as_deref(), Some("Unexpected token"));
    }
}
