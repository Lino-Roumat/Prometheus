//! What models are told about a plan, and what is read from their answers. Try every change on a real model: the words
//! of `checks.md` were tried with Qwen4 35B on the games in `trial/builds`.

use super::points::{Is, Point};
use crate::chat::rounds::LOOKED;
use crate::wire::Turn;
use regex::Regex;
use std::sync::LazyLock;

const POINTS: &str = include_str!("points.md");
const CHANGED: &str = include_str!("changed.md");
const CHECKS: &str = include_str!("checks.md");
/// Checks of one point. More only take time.
const EACH: usize = 3;

pub fn ask_for_points(wish: &str) -> Vec<Turn> {
    vec![Turn::new("system", POINTS), Turn::new("user", wish)]
}

/// A wish for a change is seldom what must work: "the potion does nothing" is the opposite of it.
pub fn ask_what_changes(wish: &str, before: &[Point], listed: bool) -> Vec<Turn> {
    let known = if before.is_empty() { String::new() } else { format!("Earlier requirements (background only, newest plans first):\n{}\n\n", list(before.iter().enumerate())) };
    let task = if listed { format!("{CHANGED}\nThe person already supplied the checklist. Return only applicable RETEST lines or NONE.") } else { CHANGED.into() };
    vec![Turn::new("system", task), Turn::new("user", format!("{known}What the person wants now:\n{wish}"))]
}

fn list<'a>(points: impl Iterator<Item = (usize, &'a Point)>) -> String {
    points.map(|(n, p)| format!("{}. {}", n + 1, p.text)).collect::<Vec<_>>().join("\n")
}

/// Pictures and sounds written as letters are not worth their place in the memory of a model.
fn without_letters(page: &str) -> std::borrow::Cow<'_, str> {
    static LETTERS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"data:[a-z]+/[^"'`)\s]{200,}"#).unwrap());
    LETTERS.replace_all(page, "data:")
}

/// `which` are the places of the points that need checks.
pub fn ask_for_checks(points: &[Point], which: &[usize], page: &str) -> Vec<Turn> {
    let wanted = list(points.iter().enumerate().filter(|(n, _)| which.contains(n)));
    vec![Turn::new("system", CHECKS), Turn::new("user", format!("The points:\n{wanted}\n\nThe page:\n\n```html\n{}\n```", without_letters(page)))]
}

/// A check that was made and did not come out as it should.
pub struct Odd<'a> {
    pub point: usize,
    pub code: &'a str,
    pub happened: String,
}

/// Small mistakes of a check look like mistakes of the game, and a repair of what is fine breaks it. So whoever wrote
/// the checks looks at both once more, and measures it again in any case: asked only for the culprit, a model named one that
/// was none.
pub fn ask_again(odd: &[Odd]) -> String {
    let all: Vec<String> = odd.iter().map(|o| format!("Point {}:\n```js\n{}\n```\n{}", o.point + 1, o.code, o.happened)).collect();
    format!("These checks were made, and it did not come out as it should:\n\n{}\n\nFollow the code step by step for each, from the start of the page to what was measured. Then answer in two parts.\n\nFirst one line for each point, which names the code that is to blame:\nPAGE 2: play() asks for card.id, but no card has an id.\nCHECK 3: it reads the shield before the card is played.\nPAGE means that somebody who plays the page misses the point as well. CHECK means that the page is fine and only the check was wrong.\n\nThen these checks once more, whole, in one ```js block, and none that is not above: repaired, or for a PAGE line one that measures the same in another way, nearer to the rule itself, such as the variable instead of the words on the page.", all.join("\n\n"))
}

/// Each check by itself, so that a mistake in one doesn't take the others along, and the point it is for.
pub fn checks_in(said: &str) -> Vec<(usize, String)> {
    static BEGINS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^[ \t]*(?:await |return )?check\(\{").unwrap());
    static POINT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\bpoint["']?\s*:\s*["']?(\d+)"#).unwrap());
    let from: Vec<usize> = BEGINS.find_iter(said).map(|m| m.start()).collect();
    let mut out: Vec<(usize, String)> = vec![];
    for (n, at) in from.iter().enumerate() {
        let part = &said[*at..from.get(n + 1).copied().unwrap_or(said.len())];
        let part = part.split("\n```").next().unwrap_or(part);
        // what stands behind the last bracket is a remark, or the beginning of the next check
        let Some(end) = part.rfind("})") else { continue };
        let code = part[..end + 2].trim().trim_start_matches("await ").trim_start_matches("return ");
        let Some(point) = POINT.captures(code).and_then(|c| c[1].parse::<usize>().ok()?.checked_sub(1)) else { continue };
        if out.iter().filter(|(p, _)| *p == point).count() < EACH {
            out.push((point, code.into()));
        }
    }
    out
}

/// What is wrong in the page, by point. Some lines say in the end that it was the check.
pub fn faults_in(said: &str) -> Vec<(usize, String)> {
    static FAULT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^[\s*-]*PAGE\s+(\d+)\s*[*:.–-]+\s*(\S.*)$").unwrap());
    static NOT_IT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^CHECK\b|\bthe (?:\w+ )?check\b").unwrap());
    FAULT.captures_iter(said).filter(|c| !NOT_IT.is_match(&c[2])).filter_map(|c| Some((c[1].parse::<usize>().ok()?.checked_sub(1)?, c[2].trim_matches(['*', ' ']).chars().take(400).collect()))).collect()
}

/// What the builder reads with the question. `begins` when there is nothing yet.
pub fn before(points: &[Point], begins: bool) -> String {
    let all = list(points.iter().enumerate());
    let first = if begins { "This is the plan, which the person sees. Each point is really tried when you are done, so build all of them now:" } else { "This is the plan, which the person sees. Each point is really tried when you are done, including any affected earlier behavior listed here:" };
    let open: Vec<String> = points.iter().enumerate().filter(|(_, p)| !p.saw.is_empty() && p.why.is_some()).map(|(n, p)| format!("Point {} did not work until now: {}", n + 1, p.why.as_deref().unwrap_or(""))).collect();
    [format!("({first}\n{all}"), open.join("\n")].into_iter().filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n") + ")"
}

fn broken(points: &[Point]) -> String {
    let one = |(n, p): (usize, &Point)| {
        let saw: Vec<String> = p.saw.iter().filter(|s| s.is == Is::Broken).map(|s| {
            if s.stuck() {
                return format!("   Tried: {}. The page never got that far. {}", s.what.trim_end_matches('.'), s.note.as_deref().unwrap_or(""));
            }
            let note = s.note.as_ref().map(|n| format!(" Meanwhile this went wrong: {n}")).unwrap_or_default();
            format!("   Tried: {}. Before: {}. After: {}.{note}", s.what.trim_end_matches('.'), s.before, s.after)
        }).collect();
        let why = p.why.as_ref().map(|w| format!("\n   Probably: {w}")).unwrap_or_default();
        format!("{}. {}\n{}{why}", n + 1, p.text, saw.join("\n"))
    };
    points.iter().enumerate().filter(|(_, p)| p.is == Some(Is::Broken)).map(one).collect::<Vec<_>>().join("\n")
}

/// What does not work, for whoever repairs it. `lost` are points that worked before the last change.
pub fn repair(name: &str, points: &[Point], lost: &[usize], how: &str) -> String {
    let lost = match lost {
        [] => String::new(),
        all => format!("\n\nBefore your last change, this still worked: {}.", all.iter().map(|n| format!("point {}", n + 1)).collect::<Vec<_>>().join(", ")),
    };
    format!("{LOOKED} Prometheus tried each point of the plan in {name}. These don't work:\n\n{}{lost}\n\nFind out why, and repair all of it now without changing what works. {how}", broken(points))
}

/// It does not get better any more. `back` when an earlier version was put back.
pub fn over(points: &[Point], back: bool) -> String {
    let back = if back { "Your last changes made it worse, so the best version from before them is there again. " } else { "" };
    let left: Vec<String> = points.iter().filter(|p| p.is == Some(Is::Broken)).map(|p| format!("- {}", p.text)).collect();
    format!("{LOOKED} {back}These points of the plan don't work yet:\n{}\n\nDon't change anything more now, and don't write code. Say in one or two short sentences what is there and what doesn't work yet.", left.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::points::Saw;

    #[test]
    fn each_check_is_read_by_itself() {
        let said = "Here:\n```js\ncheck({\n  point: 1,\n  read: () => hp,\n  act: async () => { await click('x') },\n  want: 'falls',\n});\n\n// the second\nawait check({ point: 2, read: () => 1, want: 'stays' })\ncheck({ read: () => 1 })\ncheck({ point: 0 })\n```\nThat is all })";
        let all = checks_in(said);
        assert_eq!(all.len(), 2, "{all:?}");
        assert!(all[0].0 == 0 && all[0].1.starts_with("check({\n") && all[0].1.ends_with("'falls',\n})"), "{all:?}");
        assert_eq!(all[1], (1, "check({ point: 2, read: () => 1, want: 'stays' })".into()));
        assert_eq!(checks_in(&"check({ point: 1 })\n".repeat(9)).len(), EACH);
        // it was cut off in the middle
        assert_eq!(checks_in("check({ point: 1 })\ncheck({ point: 2, read: () =>").len(), 1);
    }

    #[test]
    fn what_is_wrong_in_the_page_is_read() {
        assert_eq!(faults_in("PAGE 2: play() asks for card.id.\n**PAGE 3:** the sword hits nothing\nThe PAGE 4: no\nPAGE 5: it reshuffles, but the reshuffle check emptied the hand\nPAGE 6: CHECK - energy is spent"), [(1, "play() asks for card.id.".into()), (2, "the sword hits nothing".into())]);
    }

    #[test]
    fn the_builder_hears_what_was_measured() {
        let mut points = vec![Point::new("a deck"), Point::new("a potion heals")];
        points[1].saw = vec![Saw { what: "Drinking a potion.".into(), is: Is::Broken, before: "4".into(), after: "4".into(), note: Some("heal is not defined".into()) }];
        points[1].is = Some(Is::Broken);
        points[1].why = Some("drink() never adds health".into());
        let said = repair("game.html", &points, &[1], "Do it.");
        assert!(said.contains("2. a potion heals\n   Tried: Drinking a potion. Before: 4. After: 4. Meanwhile this went wrong: heal is not defined\n   Probably: drink() never adds health") && said.contains("still worked: point 2") && !said.contains("1. a deck"), "{said}");
        points[1].saw[0] = Saw { before: String::new(), after: String::new(), note: Some("This never came true: () => hand.length (start)".into()), ..points[1].saw[0].clone() };
        assert!(repair("game.html", &points, &[], "").contains("Tried: Drinking a potion. The page never got that far. This never came true: () => hand.length"));
        assert!(before(&points, false).contains("Point 2 did not work until now: drink()"));
        assert!(over(&points, true).contains("- a potion heals") && over(&points, true).contains("best version"));
    }
}
