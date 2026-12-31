//! Web pages written by a model, run where they can reach nothing.
//!
//! The seal has four layers, because none is enough alone:
//! 1. The frame around the page is sandboxed, so it has no storage and no way to the app's own page.
//! 2. `RULES` goes with every page and refuses every address. The app's own rules allow frames from
//!    the preview only, so a page cannot leave for another address either.
//! 3. `additionalBrowserArgs` in src-tauri/tauri.conf.json starts the whole window without a way to
//!    the internet. The first two do not cover WebRTC, the part of a browser made for video calls,
//!    which can send data on its own. The screen itself never needs the internet: everything it asks
//!    for goes through the core. The names of these arguments differ between browsers: they must be
//!    tried in the full one, not in the small one the other tests use. `--site-per-process` there keeps a page that never stops working
//!    from stopping the app too.
//! 4. `NO_CALLS` takes WebRTC away from every frame, in case a later browser drops that argument.
//!
//! A phone has another third layer, see phone/src/seal.rs.
//!
//! A page of a project's folder that is tried out (core/src/eyes/screen.rs) also gets the files beside it, from the
//! same place and only while it is tried. That place hands out nothing else, so there is still no way out.
//!
//! screens/seal.spec.ts tries to get out, and screens/installed-seal.ts does so in the installed app.

use crate::agent::pieces;
use crate::agent::page::{file, plain as file_name};
use crate::plan::open;
use crate::store::new_id;
use regex::Regex;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex, Weak};

pub const RULES: &str = "sandbox allow-scripts allow-forms; default-src 'none'; script-src 'unsafe-inline' 'unsafe-eval' blob:; \
    style-src 'unsafe-inline'; img-src data: blob:; font-src data:; media-src data: blob:; worker-src blob:; connect-src 'none'; \
    frame-src 'none'; form-action 'none'; base-uri 'none'";

/// The same for a page that gets the files beside it, from this address.
fn rules_beside(address: &str) -> String {
    let own = |rules: String, kind: &str| rules.replace(&format!("{kind} 'unsafe-inline'"), &format!("{kind} {address} 'unsafe-inline'"));
    let rules = own(own(RULES.into(), "script-src"), "style-src");
    rules.replace(" data:", &format!(" {address} data:")).replace("connect-src 'none'", &format!("connect-src {address}")).replace("worker-src", &format!("worker-src {address}"))
}

/// Sent with every page.
pub const HEADERS: [(&str, &str); 6] = [
    ("content-type", "text/html; charset=utf-8"),
    ("content-security-policy", RULES),
    ("cache-control", "no-store"),
    ("referrer-policy", "no-referrer"),
    ("x-content-type-options", "nosniff"),
    ("x-dns-prefetch-control", "off"),
];

/// Runs first in every frame of the window, also in frames that a page makes inside itself.
pub const NO_CALLS: &str = include_str!("no_calls.js");

/// Runs before the page. What a sealed page cannot have would stop many of them at their first line,
/// so it gets stand-ins. What it keeps and what goes wrong in it is told to the screen, which believes only
/// the few shapes it knows.
const FIRST: &str = concat!(include_str!("preview.js"), ";\n", include_str!("tryout.js"), ";\n", include_str!("eyes/prove.js"), ";\n", include_str!("eyes/camera.js"), ";\n", include_str!("eyes/measure.js"), ";\n", include_str!("point.js"));

/// How many pages stay ready to be shown.
const KEPT: usize = 12;

/// The folder of a project, and which of its pages is tried out.
pub struct Beside {
    pub root: PathBuf,
    pub page: String,
    /// What is inside of its scripts can be reached, see `core/src/plan/open.rs`.
    pub open: bool,
}

struct Kept {
    id: String,
    page: String,
    /// Gone when the try is over.
    beside: Option<Weak<Beside>>,
}

/// What an address leads to.
pub struct Answer {
    pub headers: Vec<(&'static str, String)>,
    pub body: Vec<u8>,
}

#[derive(Default)]
pub struct Previews(Mutex<VecDeque<Kept>>);

impl Previews {
    /// Keeps a page and returns the name it can be asked by.
    pub fn add(&self, page: &str) -> String {
        self.keep(page.into(), None)
    }

    /// The same for a page of a folder. Its scripts say what goes wrong in them only when they are asked for this way, and
    /// a drawing with its pictures can be photographed.
    pub fn add_beside(&self, page: &str, beside: &Arc<Beside>) -> String {
        static OWN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<(?:script|img)\b").unwrap());
        let (marks, theirs) = page.split_at(page.find(PAGE).map_or(0, |at| at + PAGE.len()));
        let id = self.keep(format!("{marks}{}", OWN.replace_all(theirs, "$0 crossorigin")), Some(Arc::downgrade(beside)));
        format!("{id}/{}", beside.page.split('/').map(|p| url::form_urlencoded::byte_serialize(p.as_bytes()).collect::<String>().replace('+', "%20")).collect::<Vec<_>>().join("/"))
    }

    fn keep(&self, page: String, beside: Option<Weak<Beside>>) -> String {
        let id = new_id();
        let mut all = self.0.lock().unwrap();
        all.push_back(Kept { id: id.clone(), page: format!("<!doctype html><script>{FIRST}</script>{page}"), beside });
        while all.len() > KEPT {
            all.pop_front();
        }
        id
    }

    pub fn get(&self, id: &str) -> Option<String> {
        self.0.lock().unwrap().iter().find(|k| k.id == id && k.beside.is_none()).map(|k| k.page.clone())
    }

    /// What this way leads to. `address` is where all of it is, and `library` finds a file of the interface.
    pub fn answer(&self, way: &str, address: &str, library: impl Fn(&str) -> Option<Vec<u8>>) -> Option<Answer> {
        let way = way.trim_start_matches('/');
        let headers = HEADERS.iter().map(|(name, value)| (*name, value.to_string()));
        if let Some(page) = self.get(way) {
            return Some(Answer { headers: headers.collect(), body: with_libraries(&page, library).into_bytes() });
        }
        let (page, beside, rest) = {
            let all = self.0.lock().unwrap();
            let tried = |k: &Kept| Some((k.page.clone(), k.beside.as_ref()?.upgrade()?));
            let (id, rest) = way.split_once('/').unwrap_or((way, ""));
            let own = all.iter().find(|k| k.id == id).and_then(tried).map(|(page, beside)| (page, beside, rest));
            // an address that begins with "/" means the project's folder
            own.or_else(|| all.iter().rev().find_map(tried).map(|(page, beside)| (page, beside, way)))?
        };
        let rest = file_name(rest)?;
        let (body, kind) = if rest == beside.page { (with_libraries(&page, library).into_bytes(), "text/html; charset=utf-8") } else { file(&beside.root, &rest)? };
        let opened = (beside.open && rest.ends_with(".js") && pieces::is(&rest).is_empty()).then_some(&body).and_then(|b| open::run(std::str::from_utf8(b).ok()?));
        let body = opened.map_or(body, String::into_bytes);
        let mut headers: Vec<_> = headers.collect();
        for (name, value) in &mut headers {
            match *name {
                "content-type" => *value = kind.into(),
                "content-security-policy" => *value = rules_beside(address),
                _ => {}
            }
        }
        // a sealed page counts as a stranger, also to its own files
        headers.push(("access-control-allow-origin", "*".into()));
        Some(Answer { headers, body })
    }
}

/// Where the interface asks for a library, see src/panel/libraries.ts.
const MARK: &str = "<script library=\"";
/// Where the page itself begins, see `withKept` in src/panel/page.ts.
const PAGE: &str = "<script>__prometheus.begin(";

/// Puts in the libraries a page counts on. They come with the app, because the seal lets the page fetch nothing.
/// `file` finds a file of the interface.
///
/// Marks the page wrote itself are not looked at. It could place one where the library is read as a part of the page,
/// and the words of a library never passed the seal of a phone.
pub fn with_libraries(page: &str, file: impl Fn(&str) -> Option<Vec<u8>>) -> String {
    let (mut rest, theirs) = page.split_at(page.find(PAGE).unwrap_or(0));
    let mut out = String::with_capacity(page.len());
    while let Some(at) = rest.find(MARK) {
        out.push_str(&rest[..at]);
        rest = &rest[at + MARK.len()..];
        let Some((name, after)) = rest.split_once("\">") else { break };
        rest = after;
        out.push_str("<script>");
        // names come from a list of our own
        if name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
            out.push_str(&file(&format!("libraries/{name}.js")).and_then(|code| String::from_utf8(code).ok()).unwrap_or_default());
        }
    }
    out + rest + theirs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_newest_pages_only() {
        let p = Previews::default();
        let first = p.add("<p>first</p>");
        assert!(p.get(&first).unwrap().ends_with("<p>first</p>"));
        let last = (0..KEPT).map(|n| p.add(&n.to_string())).last().unwrap();
        assert!(p.get(&first).is_none());
        assert!(p.get(&last).is_some());
    }

    #[test]
    fn a_page_that_is_tried_gets_the_files_beside_it_and_only_meanwhile() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::create_dir(root.join("my site")).unwrap();
        for (name, words) in [("my site/game.js", "let a"), ("shared.js", "let b"), (".env", "KEY")] {
            std::fs::write(root.join(name), words).unwrap();
        }
        let (p, address) = (Previews::default(), "http://preview.localhost");
        let beside = Arc::new(Beside { root, page: "my site/index.html".into(), open: false });
        let way = p.add_beside(&format!("{PAGE}{{}})</script><SCRIPT src=game.js></SCRIPT>"), &beside);
        let get = |way: &str| p.answer(way, address, |_| None).map(|a| (String::from_utf8(a.body).unwrap(), a.headers));
        let (page, headers) = get(&format!("/{way}")).unwrap();
        assert!(way.ends_with("/my%20site/index.html") && page.ends_with("<SCRIPT crossorigin src=game.js></SCRIPT>") && page.contains(&format!("{PAGE}{{}})")), "{way}");
        let rules = &headers.iter().find(|h| h.0 == "content-security-policy").unwrap().1;
        for part in ["sandbox allow-scripts allow-forms;", "script-src http://preview.localhost 'unsafe-inline'", "img-src http://preview.localhost data:", "connect-src http://preview.localhost;", "frame-src 'none'", "default-src 'none'"] {
            assert!(rules.contains(part), "{part} is not in {rules}");
        }
        let folder = way.trim_end_matches("index.html");
        assert_eq!(get(&format!("/{folder}game.js")).unwrap().0, "let a");
        assert_eq!(get("/shared.js").unwrap().0, "let b", "from the top of the project");
        assert!(get("/.env").is_none() && get(&format!("/{folder}../.env")).is_none() && p.get(way.split('/').next().unwrap()).is_none());
        let other = p.add("<p>sealed</p>");
        assert!(get(&format!("/{other}")).unwrap().1.contains(&("content-security-policy", RULES.into())));
        drop(beside);
        assert!(get("/shared.js").is_none() && get(&format!("/{way}")).is_none());
    }

    #[test]
    fn libraries_take_the_place_of_their_marks() {
        let file = |name: &str| (name == "libraries/d3.js").then(|| b"let d3".to_vec());
        let begin = format!("{PAGE}{{}})</script>");
        let d3 = "<script library=\"d3\"></script>";
        assert_eq!(with_libraries(&format!("<b>{d3}{begin}<p>"), file), format!("<b><script>let d3</script>{begin}<p>"));
        assert_eq!(with_libraries(&format!("{begin}{d3}"), file), format!("{begin}{d3}"), "not where the page wrote one");
        assert_eq!(with_libraries(d3, file), d3);
        let all = |_: &str| Some(b"secret".to_vec());
        assert_eq!(with_libraries(&format!("<script library=\"../x\"></script>{begin}"), all), format!("<script></script>{begin}"));
    }

    #[test]
    fn the_first_script_cannot_end_early() {
        assert!(!FIRST.to_lowercase().contains("</script"));
    }
}
