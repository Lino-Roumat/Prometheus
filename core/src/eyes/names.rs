//! A name that is written in two ways is the smallest mistake there is, and it stops a whole game. Told only that "ITIES
//! is not defined", Qwen4 repaired it with the wrong name once more and gave up.

use regex::Regex;
use std::collections::BTreeSet;
use std::sync::LazyLock;

/// More lines tell no more.
const LINES: usize = 12;

/// This problem, and where the unknown name stands in the page and what it is probably called.
pub fn explained(problem: &str, page: &str) -> String {
    static UNKNOWN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([A-Za-z_$][\w$]*) is not defined").unwrap());
    let Some(name) = UNKNOWN.captures(problem).map(|c| c[1].to_string()) else { return problem.into() };
    let at: Vec<String> = page.lines().enumerate().filter(|(_, l)| words(l).any(|w| w == name)).map(|(n, _)| (n + 1).to_string()).take(LINES).collect();
    if at.is_empty() {
        return problem.into();
    }
    let like = alike(&name, page).map_or(String::new(), |l| format!(" The page has {l}, so this is probably a typing mistake."));
    format!("{problem}. {name} stands in {} {} of the page.{like}", if at.len() == 1 { "line" } else { "lines" }, at.join(", "))
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$')).filter(|w| !w.is_empty())
}

/// The name the page makes that is written most like this one.
fn alike(name: &str, page: &str) -> Option<String> {
    static MADE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(?:const|let|var|function|class)\s+([A-Za-z_$][\w$]*)").unwrap());
    let made: BTreeSet<String> = MADE.captures_iter(page).map(|c| c[1].to_string()).filter(|m| m != name).collect();
    let far = |m: &String| apart(&name.to_lowercase(), &m.to_lowercase());
    made.into_iter().map(|m| (far(&m), m)).min().filter(|(far, m)| far * 5 <= name.len().max(m.len()) * 2).map(|(_, m)| m)
}

/// How many letters have to be changed, put in or taken out to make one of the other.
fn apart(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut before = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let least = (before + usize::from(x != *y)).min(row[j] + 1).min(row[j + 1] + 1);
            before = std::mem::replace(&mut row[j + 1], least);
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typing_mistake_is_named_with_its_lines() {
        let page = "<script>\nconst ITYPES = { potion: 1 }\nlet items = ITIES.potion\nfunction use() { return ITIES }\nconst MY_ITIES_2 = 1\n</script>";
        assert_eq!(explained("ITIES is not defined (line 3)", page), "ITIES is not defined (line 3). ITIES stands in lines 3, 4 of the page. The page has ITYPES, so this is probably a typing mistake.");
        // nothing is like it, so nothing is guessed
        assert_eq!(explained("shuffle is not defined", "let a = 1\nshuffle(a)"), "shuffle is not defined. shuffle stands in line 2 of the page.");
        for same in ["heal is not defined", "It looks empty."] {
            assert_eq!(explained(same, page), same);
        }
    }

    #[test]
    fn letters_are_counted() {
        assert_eq!([apart("kitten", "sitting"), apart("", "ab"), apart("same", "same")], [3, 2, 0]);
    }
}
