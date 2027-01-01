//! How long it goes on. It has an end: when all of the list works, or when it doesn't get better any more.

use super::points::{Is, Point};
use crate::agent::Files;

/// Repairs in a row that made nothing better.
const STALE: usize = 2;
/// Each takes minutes on a PC, so even one that gets better bit by bit ends somewhere.
const MOST: usize = 6;

/// A version, and how good it is.
#[derive(Clone)]
pub struct Best {
    pub points: Vec<Point>,
    /// How much of the answer was written by then.
    pub body: usize,
    pub files: Option<Files>,
    /// The page itself.
    pub code: String,
    pub folder: bool,
}

impl Best {
    /// What works counts first. What can't be said is better than what is known to be broken.
    fn score(&self) -> (usize, usize) {
        let count = |is| self.points.iter().filter(|p| p.is == Some(is)).count();
        (count(Is::Works), usize::MAX - count(Is::Broken))
    }
    fn broken(&self) -> bool {
        self.points.iter().any(|p| p.is == Some(Is::Broken))
    }
}

pub enum Turnout {
    /// Nothing on the list is broken.
    Done,
    Repair,
    /// With the version to go back to, when an earlier one was better.
    Over(Option<Best>),
}

pub struct Going {
    /// The step with the list.
    pub plan: String,
    pub(crate) work: Option<String>,
    pub rounds: usize,
    stale: usize,
    best: Option<Best>,
    /// The page as it was gone through last.
    seen: Option<String>,
    /// An earlier version was better than that one.
    worse: bool,
    /// Nothing is repaired any more. What changes now is only gone through once more.
    pub over: bool,
    /// The list says how the page is now.
    pub settled: bool,
}

impl Going {
    pub fn new(plan: String) -> Going {
        Going { plan, work: None, rounds: 0, stale: 0, best: None, seen: None, worse: false, over: false, settled: false }
    }

    pub fn is_new(&mut self, code: &str) -> bool {
        let new = self.seen.as_deref() != Some(code);
        self.seen = Some(code.into());
        new
    }

    /// A partial rollback also settles the loop. Never retry against manual changes.
    pub fn restored(&mut self, code: Option<String>, complete: bool) {
        self.seen = code;
        if !complete {
            self.best = None;
        }
        self.worse = false;
    }

    /// It has to repair something and changed nothing. The version to go back to, when an earlier one was better.
    pub fn given_up(&mut self) -> Option<Best> {
        self.over |= self.worse;
        self.best.clone().filter(|_| std::mem::take(&mut self.worse))
    }

    pub fn next(&mut self, now: Best) -> Turnout {
        let better = self.best.as_ref().is_none_or(|b| now.score() > b.score());
        let broken = now.broken();
        let was_over = self.over;
        self.rounds += 1;
        self.stale = if better { 0 } else { self.stale + 1 };
        let worse = self.best.as_ref().is_some_and(|b| now.score() < b.score());
        self.worse = worse;
        if better {
            self.best = Some(now);
        }
        if was_over {
            return if worse { Turnout::Over(self.best.clone()) } else { Turnout::Done };
        }
        if !broken {
            // where nothing can be tried any more, there is nothing to repair either
            self.over = true;
            return if worse { Turnout::Over(self.best.clone()) } else { Turnout::Done };
        }
        if self.stale >= STALE || self.rounds > MOST {
            self.over = true;
            return Turnout::Over(self.best.clone().filter(|_| worse));
        }
        Turnout::Repair
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn version(is: &[Is]) -> Best {
        Best { points: is.iter().map(|i| Point { is: Some(*i), ..Point::new("x") }).collect(), body: is.len(), files: None, code: String::new(), folder: false }
    }
    /// D for done, R for a repair, O for the end, and B when an earlier version comes back.
    fn goes(all: &[&[Is]]) -> String {
        let mut g = Going::new("p".into());
        all.iter().map(|v| match g.next(version(v)) { Turnout::Done => 'D', Turnout::Repair => 'R', Turnout::Over(None) => 'O', Turnout::Over(Some(_)) => 'B' }).collect()
    }

    #[test]
    fn it_goes_on_while_it_gets_better_and_keeps_the_best() {
        let (w, b, u) = (Is::Works, Is::Broken, Is::Unclear);
        assert_eq!(goes(&[&[w, w]]), "D");
        assert_eq!(goes(&[&[w, u]]), "D");
        assert_eq!(goes(&[&[b, b, b], &[w, b, b], &[w, w, b], &[w, w, w]]), "RRRD");
        // the same twice
        assert_eq!(goes(&[&[w, b], &[w, b], &[w, b]]), "RRO");
        assert_eq!(goes(&[&[w, b], &[b, b], &[b, b]]), "RRB");
        // nothing is known to be broken, but less is known to work
        assert_eq!(goes(&[&[w, w, b], &[w, u, u]]), "RB");
        let slow: Vec<Vec<Is>> = (0..8).map(|n| (0..9).map(|i| if i < n { w } else { b }).collect()).collect();
        assert_eq!(goes(&slow.iter().take(7).map(Vec::as_slice).collect::<Vec<_>>()), "RRRRRRO");
    }

    #[test]
    fn the_same_page_is_not_gone_through_twice() {
        let mut g = Going::new("p".into());
        assert!(g.is_new("a") && !g.is_new("a") && g.is_new("b"));
        // it was told to repair it, and made it worse and then nothing more
        assert!(matches!(g.next(version(&[Is::Works, Is::Broken])), Turnout::Repair) && g.given_up().is_none());
        assert!(matches!(g.next(version(&[Is::Broken, Is::Broken])), Turnout::Repair) && g.given_up().is_some() && g.given_up().is_none());
        let mut g = Going::new("p".into());
        // it was told to change nothing more and did it anyway
        g.over = true;
        assert!(matches!(g.next(version(&[Is::Broken])), Turnout::Done) && matches!(g.next(version(&[Is::Works])), Turnout::Done));
        assert!(matches!(g.next(version(&[Is::Broken])), Turnout::Over(Some(_))));
    }
}
