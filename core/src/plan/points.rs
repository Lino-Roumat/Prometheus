//! The list of what must work. The person's own points come first, because nobody knows better what was asked for.

use serde::{Deserialize, Serialize};

/// A longer list takes longer to go through than to play the game.
pub const MOST: usize = 16;
const LONG: usize = 220;
/// A longer wish is no point as it stands. In letters.
const SHORT: usize = 200;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Is {
    Works,
    Broken,
    /// It was gone through and nobody can say, or no check fits it.
    Unclear,
}

/// What came of one check.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Saw {
    pub what: String,
    pub is: Is,
    #[serde(default)]
    pub before: String,
    #[serde(default)]
    pub after: String,
    /// Why nothing could be measured, or what went wrong meanwhile.
    #[serde(default)]
    pub note: Option<String>,
}

impl Saw {
    /// The page never got to where the check begins, see `core/src/eyes/prove.js`. A game that deals no card can't be
    /// tried any further, and that is its mistake.
    pub fn stuck(&self) -> bool {
        self.before.is_empty() && self.note.as_deref().is_some_and(|n| n.starts_with("This never came true") || (n.starts_with("Nothing on the page fits") && !n.contains("fits undefined") && !n.contains("fits null")))
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Point {
    pub text: String,
    /// Legacy automatically inserted requirement. Retained for saved history and display.
    #[serde(default)]
    pub own: Option<String>,
    /// None until it was gone through.
    #[serde(default)]
    pub is: Option<Is>,
    #[serde(default)]
    pub saw: Vec<Saw>,
    /// How it is gone through, as a model wrote it. The next answer goes through it the same way.
    #[serde(default)]
    pub checks: Vec<String>,
    /// What is wrong in the code, as a model found out.
    #[serde(default)]
    pub why: Option<String>,
}

impl Point {
    pub fn new(text: &str) -> Point {
        Point { text: cut(text), own: None, is: None, saw: vec![], checks: vec![], why: None }
    }

    /// Whatever is unsure leaves the whole point unsure, but one thing that is wrong is enough to say so.
    pub fn judge(&mut self) {
        let any = |is| self.saw.iter().any(|s| s.is == is);
        self.is = Some(if any(Is::Broken) { Is::Broken } else if any(Is::Unclear) || self.saw.is_empty() { Is::Unclear } else { Is::Works });
        if self.is != Some(Is::Broken) {
            self.why = None;
        }
    }
}

fn cut(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(LONG).collect()
}

/// A line of a list, without its number or dash.
fn listed(line: &str) -> Option<&str> {
    let line = line.trim().trim_start_matches("> ");
    let bare = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let after = if bare.len() < line.len() { bare.strip_prefix(['.', ')'])? } else { line.strip_prefix(['-', '*', '•'])? };
    let after = after.strip_prefix(' ')?.trim();
    let count = after.chars().filter(|c| c.is_alphanumeric()).count();
    // Short expressions like "+10" and "x < 5" also carry a complete requirement.
    (count > 2 || after.contains(char::is_numeric) || (count == 2 && after.contains(['>', '<', '=', '≥', '≤']))).then_some(after)
}

pub fn lines_of(text: &str) -> impl Iterator<Item = Point> + '_ {
    text.lines().filter_map(listed).map(|l| Point::new(&l.replace("**", "")))
}

/// The points somebody wrote below each other. None when it is no list.
pub fn of_list(text: &str) -> Option<Vec<Point>> {
    let all: Vec<Point> = lines_of(text).take(MOST).collect();
    (all.len() > 1).then_some(all)
}

/// The wish itself, when nobody could write a list, such as "Add a shop on every second floor".
pub fn of_wish(text: &str) -> Option<Point> {
    let text = text.trim();
    (!text.is_empty() && text.chars().count() <= SHORT && !text.contains("```")).then(|| Point::new(text))
}

/// Keep word boundaries and every operator. Only sentence endings and spacing are cosmetic.
fn plain(text: &str) -> String {
    static TOKENS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"\w+|[^\s]").unwrap()
    });
    let text = text.trim_end_matches(['.', '!', '?', '。', '！', '？']).to_lowercase();
    TOKENS.find_iter(&text).map(|m| m.as_str()).collect::<Vec<_>>().join(" ")
}

/// Only for comparing generated outcomes to background. Match common phrasing changes
/// without guessing from a percentage of shared words. Keep order, negation and conditions.
fn phrasing(key: &str) -> String {
    let words = key.split_whitespace().collect::<Vec<_>>();
    let mut rest = words.as_slice();
    let mut result = Vec::new();
    while let [word, tail @ ..] = rest {
        rest = tail;
        match (*word, tail) {
            ("is" | "are", ["able", "to", action @ ..]) => {
                result.push("can");
                rest = action;
            }
            ("now" | "still", _) if result.last() == Some(&"can") => continue,
            ("a" | "an" | "the", [noun, ..]) if result.is_empty() && noun.starts_with(char::is_alphabetic) => continue,
            ("the", _) if matches!(result.last(), Some(&("in" | "to" | "at" | "on" | "from" | "with"))) => continue,
            ("speak", ["to", ..]) => result.push("talk"),
            _ => result.push(*word),
        }
    }
    // "You can equip armor" and "Players can equip armor" have the same subject.
    if let ["player" | "players" | "you", "can", action @ ..] = result.as_slice() {
        return action.join(" ");
    }
    result.join(" ")
}

/// Bound the planning prompt, not the saved history. Never carry old evidence or numbered scripts forward.
pub fn context<'a>(plans: impl Iterator<Item = (&'a serde_json::Value, bool)>) -> Vec<Point> {
    let mut known = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (shown, done) in plans {
        if done {
            for entry in shown["points"].as_array().into_iter().flatten() {
                // Do not turn old, engine-injected rows into current user requirements.
                if matches!(entry["own"].as_str(), Some("acts" | "again")) { continue }
                let Some(text) = entry["text"].as_str() else { continue };
                if !text.is_empty() && seen.insert(plain(text)) {
                    let mut point = Point::new(text);
                    point.own = entry["own"].as_str().map(String::from);
                    known.push(point);
                    if known.len() == MOST { return known }
                }
            }
        }
        if shown["began"] == true { break }
    }
    known
}

/// Current outcomes take priority. Require an explicit selection for an earlier point, even when
/// the planner echoes the numbered background. A failed planner must never revive the previous list.
pub fn current(wish: &str, listed: Option<Vec<Point>>, said: &str, before: &[Point]) -> Vec<Point> {
    let mut seen = std::collections::HashSet::new();
    let mut all: Vec<_> = match listed {
        Some(points) => points.into_iter().filter(|p| seen.insert(plain(&p.text))).collect(),
        None => {
            let old: Vec<_> = before.iter().map(|p| phrasing(&plain(&p.text))).collect();
            lines_of(said).filter(|p| {
                let key = plain(&p.text);
                !key.is_empty() && !old.contains(&phrasing(&key)) && seen.insert(key)
            }).take(8).collect()
        }
    };
    if all.is_empty() {
        if let Some(p) = of_wish(wish) {
            seen.insert(plain(&p.text));
            all.push(p);
        } else {
            return all;
        }
    }
    // Previous requirements are not new work.
    let requested = all.len();
    let room = MOST.saturating_sub(requested).min(2);
    let affected = said.lines().filter_map(|line| {
        let n = line.trim().strip_prefix("RETEST ")?.trim().parse::<usize>().ok()?;
        let p = before.get(n.checked_sub(1)?)?;
        seen.insert(plain(&p.text)).then_some(p)
    });
    all.extend(affected.take(room).cloned());
    all
}

/// The list as the person wrote it now. A point that reads the same keeps what is known about it.
pub fn changed(before: &[Point], now: &[String]) -> Vec<Point> {
    now.iter().map(|t| cut(t)).filter(|t| !t.is_empty()).take(MOST).map(|t| before.iter().find(|b| b.text == t).cloned().unwrap_or_else(|| Point::new(&t))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn checklist_deduplicates_before_including_retests() {
        let old = of_list("- Save the game\n- Load the game").unwrap();
        let points = current("Change the cloak", None, "- Dark cloak\n- Dark cloak!\nRETEST 1\nRETEST 2", &old);
        assert_eq!(points.len(), 3);
        assert_eq!(super::current("", None, "- Price 1.5\n- Price 15\n- Blue bottle", &old).len(), 3);
    }

    fn texts(all: &[Point]) -> Vec<&str> {
        all.iter().map(|p| p.text.as_str()).collect()
    }

    #[test]
    fn a_list_of_wishes_is_the_plan() {
        let asked = "Make me a card battle game. It needs:\n1. a deck and a hand\n2) energy, so that I choose\n- **ten** cards\n\nThanks!\n-5 is a number";
        assert_eq!(texts(&of_list(asked).unwrap()), ["a deck and a hand", "energy, so that I choose", "ten cards"]);
        assert!(of_list("Make a game.\n1. a frog").is_none() && of_list("Make a game").is_none());
        assert_eq!(of_wish("Add a shop on every second floor.").unwrap().text, "Add a shop on every second floor.");
        assert!(of_wish(&"long ".repeat(50)).is_none() && of_wish("  ").is_none());
    }

    #[test]
    fn changed_values_survive_alongside_an_unrelated_change() {
        for (old, new) in [
            ("Potion costs 1.5 gold", "Potion costs 15 gold"),
            ("Potion costs 1,5 gold", "Potion costs 15 gold"),
            ("Health +10", "Health -10"),
            ("HP > 5", "HP < 5"),
            ("x>5", "x<5"),
            ("+10", "-10"),
            ("1.5", "15"),
            ("HP >= 5", "HP > 5"),
            ("HP ≥ 5", "HP ≤ 5"),
            ("Discount 10%", "Discount 10"),
            ("Room 1 5", "Room 15"),
        ] {
            let answer = format!("- {new}\n- The bottle is blue");
            let previous = [Point::new(old)];
            assert_eq!(texts(&current("Change price and color", None, &answer, &previous)), [new, "The bottle is blue"]);
            let list = of_list(&format!("- {old}\n- {new}")).unwrap();
            assert_eq!(texts(&current("", Some(list), "RETEST 1", &previous)), [old, new]);
            let shown = serde_json::json!({"points":[{"text":old},{"text":new}]});
            assert_eq!(texts(&context([(&shown, true)].into_iter())), [old, new]);
            assert_eq!(texts(&current("", None, &format!("- {new}\nRETEST 1"), &previous)), [new, old]);
        }
    }

    #[test]
    fn reworded_background_does_not_expand_a_cloak_edit() {
        let old = of_list("- The player can talk to NPCs in town\n- Players can equip armor").unwrap();
        let reply = "- You can still speak to the NPCs in the town.\n- The player is able to equip armor!\n- The rogue wears a dark cloak";
        let wish = "Give the rogue a dark cloak";
        assert_eq!(texts(&current(wish, None, reply, &old)), ["The rogue wears a dark cloak"]);
        assert_eq!(texts(&current(wish, None, &format!("{reply}\nRETEST 2"), &old)), ["The rogue wears a dark cloak", "Players can equip armor"]);
        let explicit = of_list(reply);
        assert_eq!(current(wish, explicit, "", &old).len(), 3);
    }

    #[test]
    fn minor_wording_changes_keep_comparisons_and_signed_values() {
        let old = of_list("- The player can enter at HP >= 5\n- The potion gives +10 HP\n- The gate can open").unwrap();
        let reply = "- The gate is able to open\n- You can enter at HP>=5.\n- You can enter at HP>5\n- A potion gives -10 HP";
        assert_eq!(texts(&current("Change the rules", None, reply, &old)), ["You can enter at HP>5", "A potion gives -10 HP"]);
    }

    #[test]
    fn similar_words_can_describe_different_rules() {
        let old = of_list("- The player can equip armor\n- The knight heals the rogue\n- You can buy a red cloak").unwrap();
        let reply = "- You cannot equip armor\n- You can equip armor in combat\n- The rogue heals the knight\n- Players can buy a blue cloak";
        assert_eq!(current("Change the rules", None, reply, &old).len(), 4);
    }

    #[test]
    fn small_changes_do_not_inherit_the_game_or_echoed_points() {
        let old = of_list("- Rogue can attack\n- Armor can be equipped").unwrap();
        let wish = "Give the rogue a dark cloak";
        for reply in ["", "- Rogue can attack", "1. Armor can be equipped\n- Give the rogue a dark cloak\n- Give the rogue a dark cloak!"] {
            assert_eq!(texts(&current(wish, None, reply, &old)), [wish]);
        }
        assert!(current(&"x".repeat(300), None, "RETEST 1", &old).is_empty());
    }

    #[test]
    fn legacy_defaults_are_not_new_requirements_but_model_selected_controls_can_be() {
        let saved = serde_json::json!({"began":true,"points":[
            {"text":"The player can move or act right after the start","own":"acts"},
            {"text":"After the end a new game can begin, and it starts fresh","own":"again"},
            {"text":"The card deals damage"}
        ]});
        let before = context([(&saved, true)].into_iter());
        assert_eq!(texts(&before), ["The card deals damage"]);
        let chosen = current("Make a game", None, "- The player can move or act right after the start", &[]);
        assert_eq!(texts(&chosen), ["The player can move or act right after the start"]);
        assert!(chosen[0].own.is_none());
        assert_eq!(saved["points"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn only_selected_risks_follow_current_requirements() {
        let old = of_list("- Armor can be equipped\n- Save equipment\n- Visit town").unwrap();
        let reply = "- Equip a cloak\nRETEST 0\nRETEST 90\nRETEST 1\nRETEST 1\nRETEST 2\nRETEST 3";
        assert_eq!(texts(&current("Change equipment", None, reply, &old)), ["Equip a cloak", "Armor can be equipped", "Save equipment"]);
        let list = of_list("- Save equipment\n- Equip boots");
        assert_eq!(texts(&current("", list, "RETEST 2\nRETEST 1", &old)), ["Save equipment", "Equip boots", "Armor can be equipped"]);
    }

    #[test]
    fn earlier_requirements_survive_intervening_changes_but_never_cross_builds() {
        let first = serde_json::json!({"began":true,"points":[{"text":"Town","is":"works","checks":["old"]}]});
        let next = serde_json::json!({"points":[{"text":"Cloak"}]});
        let other = serde_json::json!({"points":[{"text":"Calculator"}]});
        let old = context([(&next,true), (&first,true), (&other,true)].into_iter());
        assert_eq!(old, [Point::new("Cloak"), Point::new("Town")]);
        assert_eq!(texts(&current("Add merchants", None, "- Buy items\nRETEST 2", &old)), ["Buy items", "Town"]);
    }

    #[test]
    fn the_person_changes_the_list_and_the_rest_stays_known() {
        let deck = Point { is: Some(Is::Works), ..Point::new("a deck") };
        assert_eq!(changed(&[deck.clone(), Point::new("a boss")], &["a deck".into(), " two  bosses ".into(), "".into()]), [deck, Point::new("two bosses")]);
    }

    #[test]
    fn one_thing_that_is_wrong_makes_the_point_wrong() {
        let saw = |is| Saw { what: "x".into(), is, before: "1".into(), after: "1".into(), note: None };
        let judged = |all: &[Is]| { let mut p = Point { saw: all.iter().map(|i| saw(*i)).collect(), ..Point::new("x") }; p.judge(); p.is.unwrap() };
        assert_eq!([judged(&[Is::Works, Is::Works]), judged(&[Is::Works, Is::Broken, Is::Unclear]), judged(&[Is::Works, Is::Unclear]), judged(&[])], [Is::Works, Is::Broken, Is::Unclear, Is::Unclear]);
    }
}
