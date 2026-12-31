//! Opens up the scripts of a page for whoever tries it. Many models put all of a game into one function, `(() => { … })()`,
//! and nobody outside can ask it how much health the hero has, or lead it to the last floor. So while a point is tried,
//! what is inside runs at the outer level. When that can't be done, such as when two scripts have the same names, the
//! script runs as it is, see `open` in `core/src/eyes/prove.js`.

use regex::{Captures, Regex};
use serde_json::json;
use std::sync::LazyLock;

/// A script this large is a library, in bytes.
const LARGEST: usize = 400_000;

struct Inside<'a> {
    /// What stands before it, such as a remark.
    before: &'a str,
    words: &'a str,
    /// It waits until the page is there.
    later: bool,
}

/// Each bracket is closed after it was opened. Without this, two such functions behind each other look like one.
fn balanced(words: &str) -> bool {
    let mut depth = 0i64;
    words.bytes().all(|b| {
        depth += i64::from(b == b'{') - i64::from(b == b'}');
        depth >= 0
    }) && depth == 0
}

fn inside(script: &str) -> Option<Inside<'_>> {
    static AT_ONCE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)^((?:\s|//[^\n]*\n|/\*.*?\*/)*);?\s*[(!]\s*(?:function\s*\w*\s*\(\s*\)|\(\s*\)\s*=>)\s*\{(.*)\}\s*(?:\)\s*\(\s*\)|\(\s*\)\s*\)|\(\s*\))\s*;?\s*$").unwrap());
    static WHEN_THERE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)^((?:\s|//[^\n]*\n|/\*.*?\*/)*)(?:document|window)\.addEventListener\(\s*["'](?:DOMContentLoaded|load)["']\s*,\s*(?:function\s*\w*\s*\(\s*\w*\s*\)|\(\s*\w*\s*\)\s*=>)\s*\{(.*)\}\s*\)\s*;?\s*$"#).unwrap());
    if script.len() > LARGEST {
        return None;
    }
    let of = |r: &Regex, later| r.captures(script).map(|c| Inside { before: c.get(1).unwrap().as_str(), words: c.get(2).unwrap().as_str(), later });
    of(&AT_ONCE, false).or_else(|| of(&WHEN_THERE, true)).filter(|i| balanced(i.words))
}

/// A script as whoever writes the checks reads it.
pub fn read(script: &str) -> String {
    inside(script).map_or(script.into(), |i| format!("{}{}", i.before, i.words))
}

/// The same script as it runs, when there is something to open.
pub fn run(script: &str) -> Option<String> {
    /// So the page can tell whether it began at all.
    const BEGAN: &str = "__prometheus.began = true;";
    static STRICT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^\s*(?:'use strict'|"use strict");?"#).unwrap());
    let i = inside(script)?;
    let first = STRICT.find(i.words).map_or(0, |m| m.end());
    let (strict, rest) = i.words.split_at(first);
    let stop = if strict.is_empty() || strict.ends_with(';') { "" } else { ";" };
    let quoted = |s: String| json!(s).to_string().replace('<', "\\u003c");
    let (opened, whole) = (quoted(format!("{strict}{stop}{BEGAN}{rest}")), quoted(format!("(() => {{{}\n}})()", i.words)));
    Some(format!("__prometheus.open({opened}, {whole}, {})", i.later))
}

fn each(html: &str, made: impl Fn(&str) -> Option<String>) -> String {
    static SCRIPT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)(<script\b([^>]*)>)(.*?)(</script\s*>)").unwrap());
    static OTHER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)\bsrc\s*=|\btype\s*=\s*["']?(?:module|importmap|application/(?:ld\+)?json|text/(?:plain|template|html))"#).unwrap());
    SCRIPT.replace_all(html, |c: &Captures| {
        let new = if OTHER.is_match(&c[2]) { None } else { made(&c[3]) };
        new.map_or_else(|| c[0].to_string(), |n| format!("{}{n}{}", &c[1], &c[4]))
    }).into_owned()
}

/// The page as whoever writes the checks reads it, and as it runs.
pub fn page_read(html: &str) -> String {
    each(html, |s| Some(read(s)))
}
pub fn page_run(html: &str) -> String {
    each(html, run)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_inside_of_one_function_comes_out() {
        assert_eq!(read("// a game\n(() => {\n  let hp = 3;\n})();\n"), "// a game\n\n  let hp = 3;\n");
        assert_eq!((read(";(function () { a() }())"), read("(function game() { a() })()")), (" a() ".into(), " a() ".into()));
        assert_eq!(read("document.addEventListener('DOMContentLoaded', () => { a() });"), " a() ");
        for same in ["let hp = 3", "(() => { a() })(); let b", "(() => { a() })(); (() => { b() })()", "(async () => { await a() })()", "const g = (() => { return 1 })()"] {
            assert_eq!(read(same), same);
            assert!(run(same).is_none(), "{same}");
        }
    }

    #[test]
    fn it_runs_with_its_rules_and_can_go_back() {
        let made = run("(() => {\n'use strict'\nlet s = '</script>' })()").unwrap();
        assert!(made.starts_with(r#"__prometheus.open("\n'use strict';__prometheus.began = true;\nlet s"#) && !made.contains('<') && made.ends_with(", false)"), "{made}");
        let page = "<script src=a.js></script><script type=\"module\">(() => { a() })()</script><SCRIPT>(() => { b() })()</SCRIPT><script>c()</script>";
        let made = page_run(page);
        assert!(made.starts_with("<script src=a.js></script><script type=\"module\">(() => { a() })()</script><SCRIPT>__prometheus.open(") && made.ends_with("</SCRIPT><script>c()</script>"), "{made}");
        assert!(page_read(page).ends_with("<SCRIPT> b() </SCRIPT><script>c()</script>"));
    }
}
