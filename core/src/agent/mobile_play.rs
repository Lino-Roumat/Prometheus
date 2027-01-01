//! An offline Play page on a phone. Keep its original files as the source; only
//! send a bounded, self-contained view of the offered page and its plain scripts/styles.
//! The phone's existing preview seal is unchanged; no file-serving route or program is opened.

use super::{page, place::{is_secret, Folder}, Agent};
use crate::problem::{Problem, Result};
use regex::Regex;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::sync::LazyLock;

const MOST: usize = 512 * 1024;
const PARTS: usize = 32;

fn unavailable() -> Problem { Problem::new("phone_play_files") }

fn safe(path: &str) -> bool {
    !path.contains([':', '\\', '\0']) && !is_secret(path)
        && !path.split('/').any(|p| p.starts_with('.') && p != "." && p != "..")
}

fn words(folder: &Folder, path: &str, endings: &[&str], left: &mut usize) -> Result<String> {
    let fits = |name: &str| Path::new(name).extension().and_then(|e| e.to_str()).is_some_and(|e| endings.iter().any(|a| e.eq_ignore_ascii_case(a)));
    if !safe(path) || !fits(path) { return Err(unavailable()); }
    let place = folder.find(path).map_err(|_| unavailable())?;
    if !place.inside || !safe(&place.name) || !fits(&place.name) || !place.path.is_file() { return Err(unavailable()); }
    folder.still(path, &place).map_err(|_| unavailable())?;
    let file = File::open(&place.path).map_err(|_| unavailable())?;
    let mut body = String::new();
    file.take(*left as u64 + 1).read_to_string(&mut body).map_err(|_| unavailable())?;
    *left = left.checked_sub(body.len()).ok_or_else(unavailable)?;
    Ok(body)
}

/// A reference relative to the offered page, not an address that the phone can choose.
fn local(page_name: &str, reference: &str) -> Result<String> {
    let raw = reference.split(['?', '#']).next().unwrap_or("");
    let path = page::plain(raw).ok_or_else(unavailable)?;
    if path.is_empty() || path.starts_with("//") || !safe(&path) { return Err(unavailable()); }
    let mut parts: Vec<&str> = if path.starts_with('/') { vec![] } else { page_name.rsplit_once('/').map_or_else(Vec::new, |(parent, _)| parent.split('/').collect()) };
    for part in path.split('/') {
        match part {
            "" | "." => (),
            ".." => { parts.pop().ok_or_else(unavailable)?; }
            name => parts.push(name),
        }
    }
    Ok(parts.join("/"))
}

static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<!--.*?-->|<script\b(?:"[^"]*"|'[^']*'|[^'">])*?>.*?</script\s*>|<style\b[^>]*>.*?</style\s*>|<link\b(?:"[^"]*"|'[^']*'|[^'">])*?>"#).unwrap());
static ATTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)\s+([\w:-]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+)))?"#).unwrap());
static END_SCRIPT: LazyLock<Regex> = LazyLock::new(|| Regex::new("(?i)</script").unwrap());
static END_STYLE: LazyLock<Regex> = LazyLock::new(|| Regex::new("(?i)</style").unwrap());

fn attrs(tag: &str) -> Vec<(&str, &str)> {
    ATTR.captures_iter(tag).filter_map(|c| Some((c.get(1)?.as_str(), c.get(2).or_else(|| c.get(3)).or_else(|| c.get(4)).map_or("", |v| v.as_str())))).collect()
}

fn bundle(folder: &Folder, name: &str) -> Result<String> {
    let mut left = MOST;
    let html = words(folder, name, &["html", "htm"], &mut left)?;
    let mut out = String::new();
    let mut at = 0;
    let mut count = 0;
    for m in TAG.find_iter(&html) {
        let tag = m.as_str();
        let lower = tag.to_ascii_lowercase();
        let (open, script) = if lower.starts_with("<script") {
            // The ending of the opening tag, before the script's own words.
            let mut quote = None;
            let end = tag.char_indices().find(|&(_, c)| {
                if let Some(q) = quote { if c == q { quote = None; } }
                else if c == '\'' || c == '"' { quote = Some(c); }
                else if c == '>' { return true; }
                false
            }).map(|(i, _)| i).ok_or_else(unavailable)?;
            (&tag[..end], true)
        } else if lower.starts_with("<link") { (tag, false) } else { continue };
        let attributes = attrs(open);
        let get = |key: &str| attributes.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| *v);
        let reference = if script { get("src") } else if get("rel").is_some_and(|r| r.eq_ignore_ascii_case("stylesheet")) { get("href") } else { None };
        let Some(reference) = reference else { continue };
        count += 1;
        if count > PARTS { return Err(unavailable()); }
        let path = local(name, reference)?;
        let content = words(folder, &path, if script { &["js", "mjs"] } else { &["css"] }, &mut left)?;
        out.push_str(&html[at..m.start()]);
        if script {
            if get("type").is_some_and(|t| !matches!(t.to_ascii_lowercase().as_str(), "" | "text/javascript" | "application/javascript")) {
                return Err(unavailable());
            }
            if get("defer").is_some() || get("async").is_some() {
                let code = serde_json::to_string(&content)?.replace('<', "\\u003c");
                out.push_str(&format!("<script>addEventListener('DOMContentLoaded',()=>{{const s=document.createElement('script');s.textContent={code};document.head.append(s)}})</script>"));
            } else {
                out.push_str("<script>");
                out.push_str(&END_SCRIPT.replace_all(&content, "<\\/script"));
                out.push_str("</script>");
            }
        } else {
            // No attributes from the host page are interpreted by Prometheus.
            out.push_str("<style>");
            out.push_str(&END_STYLE.replace_all(&content, "<\\/style"));
            out.push_str("</style>");
        }
        at = m.end();
    }
    out.push_str(&html[at..]);
    if out.len() > MOST { return Err(unavailable()); }
    Ok(out)
}

impl Agent {
    pub(crate) fn phone_app(&self, step: &str) -> Result<String> {
        let (root, page) = self.apps.mobile_files(step)?;
        bundle(&Folder { root, never: self.never.clone() }, &page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn only_the_offered_page_and_its_direct_scripts_and_styles_are_read() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap().join("game");
        fs::create_dir_all(root.join("web")).unwrap();
        fs::write(root.join("web/index.html"), "<!-- <script src='missing.js'></script> --><script>const text = '<link href=x>';</script><link rel='stylesheet' href='../art.css'><script src='game%20code.js?v=1'></script>").unwrap();
        fs::write(root.join("art.css"), "body{color:red}").unwrap();
        fs::write(root.join("web/game code.js"), "const score=2;").unwrap();
        fs::write(root.join("unrelated.js"), "NOT FOR PLAY").unwrap();
        let folder = Folder { root, never: vec![] };
        let page = bundle(&folder, "web/index.html").unwrap();
        assert!(page.contains("<style>body{color:red}</style>") && page.contains("<script>const score=2;</script>"));
        assert!(!page.contains("NOT FOR PLAY"));
        for no in ["../../outside.js", "/.git/a.js", "https://example.com/a.js", "//other/a.js", "%2eenv", "C:/x.js"] {
            assert!(local("web/index.html", no).is_err(), "{no}");
        }
        fs::write(folder.root.join("web/index.html"), "<script src='../unrelated.js'></script>").unwrap();
        let folder = Folder { never: vec![folder.root.join("unrelated.js")], ..folder };
        assert!(bundle(&folder, "web/index.html").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn links_cannot_read_other_folders_or_hidden_files() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap().join("game");
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::write(root.join(".git/a.js"), "secret").unwrap();
        fs::write(root.join("../outside.js"), "secret").unwrap();
        let folder = Folder { root, never: vec![] };
        for dest in ["../outside.js", ".git/a.js"] {
            let at = folder.root.join("alias.js");
            std::os::unix::fs::symlink(dest, &at).unwrap();
            fs::write(folder.root.join("index.html"), "<script src='alias.js'></script>").unwrap();
            assert!(bundle(&folder, "index.html").is_err());
            fs::remove_file(at).unwrap();
        }
    }

    #[test]
    fn a_large_or_non_utf8_page_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let folder = Folder { root: tmp.path().canonicalize().unwrap(), never: vec![] };
        fs::write(folder.root.join("index.html"), vec![b'a'; MOST + 1]).unwrap();
        assert!(bundle(&folder, "index.html").is_err());
        fs::write(folder.root.join("index.html"), [0xff]).unwrap();
        assert!(bundle(&folder, "index.html").is_err());
    }
}
