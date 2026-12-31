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
    /// One that every game has. The screen has its own words for it.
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

    fn own(name: &str, text: &str) -> Point {
        Point { own: Some(name.into()), ..Point::new(text) }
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

/// What no game can do without, and what nobody thinks of asking for. A hero that couldn't move and a second round that
/// never began were the most frequent mistakes of real models.
pub fn of_every_game() -> Vec<Point> {
    vec![Point::own("acts", "The player can move or act right after the start"), Point::own("again", "After the end a new game can begin, and it starts fresh")]
}

/// A line of a list, without its number or dash.
fn listed(line: &str) -> Option<&str> {
    let line = line.trim().trim_start_matches("> ");
    let bare = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let after = if bare.len() < line.len() { bare.strip_prefix(['.', ')'])? } else { line.strip_prefix(['-', '*', '•'])? };
    let after = after.strip_prefix(' ')?.trim();
    (after.chars().filter(|c| c.is_alphanumeric()).count() > 2).then_some(after)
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

fn plain(text: &str) -> String {
    text.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Puts new points behind those from before, which have to work still. What was said before is not listed twice.
pub fn with(before: Vec<Point>, new: Vec<Point>) -> Vec<Point> {
    let mut all: Vec<Point> = before.into_iter().filter(|b| !new.iter().any(|n| plain(&n.text) == plain(&b.text))).map(|p| Point { is: None, ..p }).collect();
    all.extend(new);
    // the oldest go first, but not what every game needs
    while all.len() > MOST {
        let at = all.iter().position(|p| p.own.is_none()).unwrap_or(0);
        all.remove(at);
    }
    all
}

/// The list as the person wrote it now. A point that reads the same keeps what is known about it.
pub fn changed(before: &[Point], now: &[String]) -> Vec<Point> {
    now.iter().map(|t| cut(t)).filter(|t| !t.is_empty()).take(MOST).map(|t| before.iter().find(|b| b.text == t).cloned().unwrap_or_else(|| Point::new(&t))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn what_worked_before_stays_on_the_list_and_is_gone_through_again() {
        let mut deck = Point { is: Some(Is::Works), checks: vec!["check({})".into()], ..Point::new("a deck") };
        let all = with(vec![deck.clone(), Point::new("Add poison")], vec![Point::new("add poison!")]);
        deck.is = None;
        assert_eq!(all, [deck, Point::new("add poison!")]);
        let many = |n: usize| (0..n).map(|n| Point::new(&format!("point {n}"))).collect::<Vec<_>>();
        let all = with([of_every_game(), many(MOST)].concat(), vec![Point::new("new")]);
        assert_eq!((all.len(), all[0].own.as_deref(), all[2].text.as_str(), all[MOST - 1].text.as_str()), (MOST, Some("acts"), "point 3", "new"));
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
