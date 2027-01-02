//! What a model is told while it works on an answer with Max. Measured on a real small model: try any change to
//! these words there as well.

/// Calculator access is optional, even when comparing several answers.
pub const TOOL: &str = "\n\nUse calculate when it helps you verify a result.";

pub fn found(what: &str) -> String {
    format!("\n\n[This was looked up for it:\n{what}\n]")
}

/// What opening a page showed, see open.rs.
pub fn opened(trouble: &[String]) -> String {
    match trouble {
        [] => "It was opened and its buttons and keys were pressed, and no errors came up.".into(),
        all => format!("It was opened and its buttons and keys were pressed, and this went wrong:\n- {}", all.join("\n- ")),
    }
}

/// Said when a model wrote a program and guessed what comes out, see ran.rs.
pub fn prints(what: &str) -> String {
    format!("Your JavaScript was run now, and this is what it really prints:\n{what}\n\nSay your whole answer again with that instead of what you guessed, as if it were the first time.")
}

/// Answers are called by letters. With numbers, a small model that found "16" said that answer 16 is the best.
fn letter(n: usize) -> char {
    (b'A' + n as u8) as char
}

/// Several answers side by side, each with what is known about it.
pub fn compare(answers: &[(&str, Option<String>)]) -> String {
    let all: String = answers.iter().enumerate().map(|(n, (a, known))| format!("\n\n=== Answer {} ===\n{a}{}", letter(n), known.as_ref().map(|k| format!("\n(About answer {}: {k})", letter(n))).unwrap_or_default())).collect();
    format!(
        "\n\n[Don't answer this yourself now. Here are {} answers that were written to it, each without knowing the others.{all}\n\n=== End ===\n\nFind the best one. Any of them can be wrong, also when several say the same.\nChoose the most accurate and complete answer for the request. Decide how to evaluate the candidates; explain the relevant evidence. A right answer goes before one that only looks better, and more than was asked is not better.\nEnd with a line that holds only \"Best:\" and its letter.]",
        answers.len()
    )
}

/// What was said while comparing, for whoever repairs the best of them and doesn't see the others.
pub fn judged(n: usize, said: &str) -> String {
    format!("(It was compared with others. In these notes it is called Answer {}.)\n\n{said}", letter(n))
}

pub fn check(answer: &str, known: Option<&str>) -> String {
    let known = known.map(|k| format!("\n(About this answer: {k})")).unwrap_or_default();
    format!(
        "\n\n[This answer is about to be given:\n\n=== Answer ===\n{answer}{known}\n=== End ===\n\nLook for real mistakes relevant to the request. Choose how to verify the answer.\nOnly what is wrong or missing counts, not what could be said in another way. When you find something, say exactly where, why it is wrong, and what is right.\nEnd with a line that holds only \"Verdict: fine\" or \"Verdict: repair\".]"
    )
}

pub fn better(answer: &str, notes: &str) -> String {
    format!(
        "\n\n[This is the best answer so far:\n\n=== Answer ===\n{answer}\n=== End ===\n\nThis was said about it, and can be wrong itself:\n\n{notes}\n\n=== End ===\n\nWrite the final answer. Work out yourself whether each of these points is right. Repair what is really wrong, add what is really missing, and leave the rest as it is, just as complete as before. Write only the answer itself, not a word about this note or about what you changed.]"
    )
}

/// Explicit comparison of work: the model chooses review and testing methods.
pub const REVIEW: &str = "Review your work against the request. Choose how to inspect, test and correct relevant issues using your tools, without adding unrelated changes. If nothing needs changing, say so.";
pub const TELL: &str = "Summarize your work: what changed, how to try it, and what you could not verify.";

/// The first letter after the last "Best", or the last one in the last line.
fn best_in(said: &str, of: usize) -> Option<usize> {
    let lines: Vec<&str> = said.lines().filter(|l| !l.trim().is_empty()).collect();
    let name = |word: &&str| matches!(word.as_bytes(), [b'A'..=b'Z']);
    let words = |t: &str| t.split(|c: char| !c.is_alphanumeric()).filter(name).map(|w| (w.as_bytes()[0] - b'A') as usize).collect::<Vec<_>>();
    let after = lines.iter().rev().find_map(|l| {
        let at = ["Best", "best", "BEST"].iter().filter_map(|w| l.rfind(w)).max()?;
        words(&l[at..]).first().copied()
    });
    let last = lines.last().and_then(|l| words(l).pop());
    after.or(last).filter(|n| *n < of)
}

/// The answer that somebody took who read those with these results. Some name the result they find right, and no letter.
pub fn chosen(said: &str, results: &[Option<String>]) -> Option<usize> {
    let named = || result(said).and_then(|r| results.iter().position(|a| a.as_ref() == Some(&r)));
    best_in(said, results.len()).or_else(named)
}

/// What it found, when it says that there is something to repair.
pub fn wrong_in(said: &str) -> Option<&str> {
    let low = said.to_lowercase();
    let at = low.rfind("verdict")?;
    let verdict = &low[at..];
    if !verdict.contains("repair") || verdict.contains("no repair") || verdict.contains("nothing to repair") {
        return None;
    }
    // some letters change their length when they are made small
    let what = said.get(..at).unwrap_or(said).trim_end_matches(|c: char| c.is_whitespace() || "*#_\"".contains(c));
    Some(what).filter(|w| !w.trim().is_empty())
}

/// Ignore simple bold spans, but keep operators such as 2**3, case, signs and word boundaries.
fn plain(t: &str) -> String {
    let mut out = String::new();
    let mut rest = t;
    while let Some((before, after)) = rest.split_once("**") {
        out.push_str(before);
        let span = after.split_once("**").filter(|(bold, tail)| {
            (before.is_empty() || before.ends_with(char::is_whitespace))
                && !bold.is_empty() && !bold.contains('*') && !bold.contains('\n')
                && !tail.starts_with(char::is_alphanumeric)
        });
        if let Some((bold, tail)) = span {
            out.push_str(bold);
            rest = tail;
        } else {
            out.push_str("**");
            rest = after;
        }
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn same(a: &str, b: &str) -> bool {
    plain(a) == plain(b)
}

/// Prefer missing an agreement over giving two votes to different quantities.
pub fn result(said: &str) -> Option<String> {
    let last = said.lines().rev().find(|l| !l.trim().is_empty())?.trim();
    if last.starts_with("```") {
        return None;
    }
    let line = plain(last);
    let labeled = line.split_once(':').filter(|(label, _)| {
        matches!(label.trim().to_lowercase().as_str(), "answer" | "final answer" | "result" | "réponse" | "réponse finale" | "résultat")
    });
    let text = labeled.map_or(line.as_str(), |(_, t)| t.trim());
    let text = text.strip_suffix('.').unwrap_or(text).trim_end();
    if text.chars().count() > 80 || !text.contains(char::is_alphanumeric) {
        return None;
    }
    if !text.contains(|c: char| c.is_ascii_digit()) {
        labeled?;
        // A weekday has no case-sensitive units.
        let lower = text.to_lowercase();
        if matches!(lower.as_str(), "monday" | "tuesday" | "wednesday" | "thursday" | "friday" | "saturday" | "sunday") {
            return Some(lower);
        }
    }
    Some(text.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_result_is_what_the_last_line_says() {
        let same = |a: &str, b: &str| result(a).is_some() && result(a) == result(b);
        assert!(same("7 and 12.\n\nAnswer: 10 packs", "So it is this.\n**Answer:** 10 packs.\n\n"));
        assert!(!same("Answer: 317,403", "answer: 317403"));
        assert!(same("Réponse : 3,5 kg", "Answer: **3,5 kg**."));
        for (a, b) in [("5 hours", "5 minutes"), ("5%", "5"), ("−5", "5"), ("5 > 3", "5 < 3"), ("5 MB", "5 Mb"), ("2**3", "23"), ("10 packs", "10")] {
            assert!(!same(a, b), "{a} vs {b}");
        }
        assert!(same("Answer: Thursday", "It was a Friday? No.\n\n**Answer: thursday**"));
        assert!(same("Answer: 22:47", "Final answer: 22:47"));
        assert!(same("The total is **16**.", "Let me see.\nThe total is 16"));
        assert!(!same("Answer: 12:47", "Answer: 22:47"));
        assert!(!same("Answer: 3.5", "Answer: 35"));
        assert!(!same("Réponse : 3,5", "Réponse : 35"));
        assert!(!same("Answer: -5", "Answer: 5"));
        assert!(!same("Answer: 6 hours 47 minutes", "Answer: 6 hours 40 minutes"));
        let all = [result("Answer: 413"), None, result("Answer: 407 minutes")];
        assert_eq!(chosen("Both B and C are clear. 445 - 38 = 407.\n\nAnswer: 407 minutes", &all), Some(2));
        assert_eq!(chosen("407 is wrong.\nBest: A\n\nAnswer: 413", &all), Some(0));
        assert_eq!(chosen("None is right.\nAnswer: 12", &all), None);
        // these don't come down to one
        for t in ["", "I hope this helps!", "Here it is:\n```js\nadd(2, 3)\n```", "Answer:", "1. Boil it for 10 minutes in a large pot with salt, and stir it now and then so that nothing sticks to it."] {
            assert_eq!(result(t), None, "{t}");
        }
    }

    #[test]
    fn a_choice_is_found_however_it_is_written() {
        assert_eq!(best_in("Answer A is wrong.\n\n**Best: C**", 4), Some(2));
        assert_eq!(best_in("The best is hard to say.\nBest: Answer B", 4), Some(1));
        assert_eq!(best_in("Best: A\n\n", 4), Some(0));
        assert_eq!(best_in("I take\nAnswer D", 4), Some(3));
        assert_eq!(best_in("**BEST:** B.", 4), Some(1));
        // the result, a letter that nobody has, and no choice at all
        assert_eq!(best_in("Best: 3", 4), None);
        assert_eq!(best_in("Best: K", 4), None);
        assert_eq!(best_in("None of them.", 4), None);
    }

    #[test]
    fn a_verdict_is_only_believed_when_it_is_clear() {
        assert_eq!(wrong_in("The sum is 12, not 13.\n\n**Verdict: repair**"), Some("The sum is 12, not 13."));
        assert_eq!(wrong_in("All good.\nVerdict: fine"), None);
        assert_eq!(wrong_in("Verdict: nothing to repair"), None);
        assert_eq!(wrong_in("The verdict was hard. It has a mistake."), None);
        assert_eq!(wrong_in("Verdict: repair"), None);
    }

    #[test]
    fn answers_are_the_same_without_their_marks() {
        assert!(same("**Paris** is it.", "Paris  is it."));
        assert!(!same("It is 5.", "It is -5."));
    }
}
