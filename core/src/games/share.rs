//! A game as one file with everything in it: the kit, the pictures and the sounds. It opens in every browser, without
//! the internet, and can be put on a website as it is.

use crate::agent::page::{file, plain};
use crate::preview::libraries;
use crate::problem::{Problem, Result};
use base64::Engine;
use regex::{Captures, Regex};
use std::path::Path;
use std::sync::LazyLock;

/// The most a shared file may hold.
const MOST: usize = 150 << 20;
/// What was sealed here can't reach the internet at a friend's either.
const RULES: &str = "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'unsafe-inline' 'unsafe-eval' blob:; style-src 'unsafe-inline'; img-src data: blob:; font-src data:; media-src data: blob:; worker-src blob:; connect-src data: blob:\">";
const TOP: &str = "<!doctype html><meta charset=\"utf-8\">";

macro_rules! regex {
    ($r:literal) => {{
        static R: LazyLock<Regex> = LazyLock::new(|| Regex::new($r).unwrap());
        &*R
    }};
}

/// A page of a chat. `marks` say which libraries it counts on, see src/panel/libraries.ts, and `part` finds them.
pub fn page(marks: &str, html: &str, part: impl Fn(&str) -> Option<Vec<u8>>) -> String {
    // the kit for games does without it, the others leave there what they are
    let around = if marks.is_empty() { "" } else { "<script>window.__prometheus={libraries:{}}</script>" };
    format!("{TOP}{RULES}{around}{}{html}", libraries(marks, part))
}

/// A page of a project's folder, with what it loads from beside it. `internet` when it may use that.
pub fn folder(root: &Path, way: &str, internet: bool) -> Result<String> {
    let beside = Beside { root, folder: way.rsplit_once('/').map_or("", |(f, _)| f) };
    let html = beside.text(way.rsplit('/').next().unwrap_or(way)).ok_or(Problem::new("app_gone"))?;
    let html = regex!(r#"(?is)(<script\b[^>]*?)\ssrc\s*=\s*["']?([^"'\s>]+)["']?([^>]*)>\s*</script\s*>"#).replace_all(&html, |c: &Captures| {
        let Some(code) = beside.text(&c[2]) else { return c[0].to_string() };
        // our own kit holds no names of files
        let code = if c[2].ends_with(super::KIT) { code } else { beside.filled(&code) };
        format!("{}{}>{}</script>", &c[1], &c[3], code.replace("</script", "<\\/script"))
    });
    let html = regex!(r"(?i)<link\b[^>]*>").replace_all(&html, |c: &Captures| {
        let style = regex!(r#"(?i)\brel\s*=\s*["']?stylesheet"#).is_match(&c[0]);
        let way = regex!(r#"(?i)\bhref\s*=\s*["']?([^"'\s>]+)"#).captures(&c[0]).filter(|_| style);
        way.and_then(|w| beside.text(&w[1])).map_or_else(|| c[0].to_string(), |css| format!("<style>{}</style>", beside.filled(&css).replace("</style", "<\\/style")))
    });
    // scripts that fetch each other by name find nothing in a single file
    if regex!(r#"(?:\bfrom|\bimport)\s*\(?\s*["']\.{0,2}/[^"'\n]+["']"#).is_match(&html) {
        return Err(Problem::new("cannot_share"));
    }
    let rules = if internet { "" } else { RULES };
    let whole = format!("{TOP}{rules}{}", beside.filled_outside(&html));
    if whole.len() > MOST { Err(Problem::new("too_big_to_share")) } else { Ok(whole) }
}

struct Beside<'a> {
    root: &'a Path,
    /// Where the page lies in it.
    folder: &'a str,
}

impl Beside<'_> {
    fn read(&self, way: &str) -> Option<(Vec<u8>, &'static str)> {
        let way = plain(way.split(['?', '#']).next()?)?;
        if way.contains("://") || way.starts_with("data:") || way.is_empty() {
            return None;
        }
        let mut at: Vec<&str> = if way.starts_with('/') { vec![] } else { self.folder.split('/').filter(|p| !p.is_empty()).collect() };
        for part in way.split('/') {
            match part {
                "" | "." => {}
                ".." => drop(at.pop()?),
                p => at.push(p),
            }
        }
        // nothing with passwords and nothing outside of the project
        file(self.root, &at.join("/")).filter(|(data, _)| data.len() < MOST)
    }

    fn text(&self, way: &str) -> Option<String> {
        self.read(way).map(|(data, _)| String::from_utf8_lossy(&data).into_owned())
    }

    fn address(&self, way: &str) -> Option<String> {
        self.read(way).map(|(data, kind)| format!("data:{};base64,{}", kind.replace("; ", ";"), base64::engine::general_purpose::STANDARD.encode(data)))
    }

    /// With the pictures and sounds it names instead of their names.
    fn filled(&self, code: &str) -> String {
        const NAMED: &str = r#"(["'`])([^"'`\n<>(){}$]{1,200}\.(?i:png|jpe?g|gif|webp|svg|ico|mp3|wav|ogg|m4a|mp4|webm|woff2?|ttf|json|txt|csv|glsl))["'`]"#;
        static NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(NAMED).unwrap());
        let code = NAME.replace_all(code, |c: &Captures| self.address(&c[2]).map_or_else(|| c[0].to_string(), |a| format!("{}{a}{}", &c[1], &c[1])));
        regex!(r"\burl\(\s*([^)'\x22\s]+)\s*\)").replace_all(&code, |c: &Captures| self.address(&c[1]).map_or_else(|| c[0].to_string(), |a| format!("url({a})"))).into_owned()
    }

    /// The same for all of a page except its long scripts, which hold the kit or were filled already.
    fn filled_outside(&self, html: &str) -> String {
        let mut out = String::with_capacity(html.len());
        let mut last = 0;
        for m in regex!(r"(?is)<script\b.*?</script\s*>").find_iter(html) {
            out.push_str(&self.filled(&html[last..m.start()]));
            let code = m.as_str();
            out.push_str(&if code.len() > 200_000 { code.to_string() } else { self.filled(code) });
            last = m.end();
        }
        out + &self.filled(&html[last..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_of_a_chat_takes_its_kit_along() {
        let part = |name: &str| (name == "libraries/game-kit.js").then(|| b"let kit".to_vec());
        let whole = page("<script library=\"game-kit\"></script>", "<!doctype html><title>Bees</title><script>startGame()</script>", part);
        assert!(whole.starts_with(TOP) && whole.contains("connect-src data:"));
        assert!(whole.contains("<script>let kit</script><!doctype html><title>Bees</title><script>startGame()</script>"), "{whole}");
        assert!(!page("", "<p>", part).contains("__prometheus"));
    }

    #[test]
    fn a_page_of_a_folder_takes_what_lies_beside_it() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::create_dir_all(root.join("web/art")).unwrap();
        for (name, words) in [
            ("web/index.html", "<!doctype html><link rel=\"stylesheet\" href=\"look.css\"><img src=\"art/me.png\"><script src=\"game-kit.js\"></script><script defer src=\"./game.js\"></script><script src=\"https://x.org/a.js\"></script>"),
            ("web/look.css", "body { background: url(art/me.png) }"),
            ("web/game.js", "loadSprite('me', 'art/me.png'); load('/.env'); load(\"art/none.png\"); say('</script>')"),
            ("web/game-kit.js", "kit('art/me.png')"),
            ("web/art/me.png", "PNG"),
            (".env", "KEY"),
        ] {
            std::fs::write(root.join(name), words).unwrap();
        }
        let whole = folder(&root, "web/index.html", false).unwrap();
        let me = "data:image/png;base64,UE5H";
        for part in [&format!("<style>body {{ background: url({me}) }}</style>")[..], &format!("<img src=\"{me}\">"), "<script>kit('", &format!("<script defer>loadSprite('me', '{me}'); load('/.env'); load(\"art/none.png\"); say('<\\/script>')</script>"), "<script src=\"https://x.org/a.js\"></script>", "Content-Security-Policy"] {
            assert!(whole.contains(part), "{part} is not in {whole}");
        }
        assert!(!whole.contains("KEY") && !folder(&root, "web/index.html", true).unwrap().contains("Security-Policy"));
        std::fs::write(root.join("web/index.html"), "<script type=\"module\">import { a } from './game.js'</script>").unwrap();
        assert_eq!(folder(&root, "web/index.html", false).unwrap_err().code, "cannot_share");
    }
}
