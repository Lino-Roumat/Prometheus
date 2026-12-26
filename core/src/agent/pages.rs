//! Trying out a page of the project. Whether a page or a game works can't be seen from reading it, so a screen opens it
//! where nobody sees it, presses its buttons and keys or plays it as the model says, and tells what went wrong. It runs
//! in the seal of `core/src/preview.rs`, see `src/panel/tryOut.ts`. A model that forgets is reminded: whatever it
//! changed is tried before its answer ends.

use super::look::{spec, walk, word};
use super::place::Place;
use super::session::Session;
use super::show::is_page;
use crate::events::Event;
use crate::preview::Beside;
use crate::screens::Screens;
use crate::tools::{At, Deed, Missing, Outcome, Tool, ToolSpec};
use async_trait::async_trait;
use regex::Regex;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::Duration;

pub const TRY: &str = "try_page";

/// It takes some seconds, or longer while the window is not in view.
const PATIENCE: Duration = Duration::from_secs(90);
/// A screen that is there says at once that it will.
const HEARD: Duration = Duration::from_secs(5);
/// Pages that are tried at the end of an answer.
const MOST: usize = 3;
/// How many files are looked through for the pages that use a script.
const LOOKED: usize = 3000;
const BIGGEST: u64 = 1 << 20;
/// How much of what the page says goes to the model, in letters.
const SEEN: usize = 1200;
const RETURNED: usize = 3000;

/// What a screen found out about a page.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Tried {
    trouble: Vec<String>,
    /// What it wanted from the internet, which is closed there.
    blocked: Vec<String>,
    /// The words on it at the end.
    seen: String,
    /// Whether its drawings changed at the end. None when it has none that can be compared.
    moves: Option<bool>,
    /// What the model's script gave back, or why it broke off.
    returned: Option<String>,
    broke: Option<String>,
}

#[derive(Default)]
pub struct Pages {
    screens: Screens<Tried>,
    /// Require a fresh check when another answer offers a page that previously failed.
    failed: Mutex<BTreeSet<PathBuf>>,
    now: Mutex<HashMap<String, Trying>>,
}

/// A page that is being tried, and its folder.
struct Trying {
    beside: Arc<Beside>,
    heard: bool,
}

impl Pages {
    fn now(&self) -> MutexGuard<'_, HashMap<String, Trying>> {
        self.now.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn beside(&self, ask: &str) -> Option<Arc<Beside>> {
        self.now().get(ask).map(|t| t.beside.clone())
    }

    /// A screen has heard it, and opens the page as soon as it can.
    pub fn heard(&self, ask: &str) {
        if let Some(t) = self.now().get_mut(ask) {
            t.heard = true;
        }
    }

    /// Ends when no screen is there.
    async fn nobody(&self, beside: &Arc<Beside>) {
        tokio::time::sleep(HEARD).await;
        if self.now().values().any(|t| t.heard && Arc::ptr_eq(&t.beside, beside)) {
            std::future::pending::<()>().await;
        }
    }

    pub fn tried(&self, ask: &str, tried: Tried) {
        self.screens.answer(ask, tried);
    }

    /// None when no screen could open it.
    async fn open(&self, session: &Session, page: &str, html: String, script: Option<String>) -> Option<Tried> {
        /// Closes the folder again, also when the person presses Stop meanwhile.
        struct Open<'a>(&'a Pages, String);
        impl Drop for Open<'_> {
            fn drop(&mut self) {
                self.0.now().remove(&self.1);
            }
        }
        let beside = Arc::new(Beside { root: session.folder.root.clone(), page: page.into() });
        let mut open = None;
        let event = |ask: String| {
            self.now().insert(ask.clone(), Trying { beside: beside.clone(), heard: false });
            open = Some(Open(self, ask.clone()));
            Event::TryPage { ask, html, script }
        };
        tokio::select! {
            tried = self.screens.ask(&session.tell, PATIENCE, event) => tried,
            _ = self.nobody(&beside) => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Check {
    Due,
    Skipped,
    Passed,
    Failed,
    Offline,
    Unopened,
}

/// What a page may be made of, so that a change there is a change to it.
pub fn matters(path: &str) -> bool {
    is_page(path) || Path::new(path).extension().is_some_and(|e| ["js", "mjs", "css", "json"].iter().any(|k| e.eq_ignore_ascii_case(k)))
}

/// Why a page can't be opened by itself. Its words say it, or what lies beside it.
fn needs(html: &str, folder: &Path) -> Option<&'static str> {
    static FILLED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{%.*?%\}|<%.*?%>|<\?php|<\?=").unwrap());
    static BUILT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)<script\b[^>]*\bsrc\s*=\s*["']?[^"'\s>]+\.(?:tsx?|jsx|vue|svelte)\b|%PUBLIC_URL%"#).unwrap());
    static BUILDERS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""(?:vite|webpack|parcel|rollup|esbuild|react-scripts|next|nuxt|astro|@sveltejs/kit|@angular/cli)"\s*:"#).unwrap());
    if FILLED.is_match(html) {
        return Some("its server");
    }
    let built = || std::fs::read_to_string(folder.join("package.json")).is_ok_and(|p| BUILDERS.is_match(&p));
    (BUILT.is_match(html) || built()).then_some("its build")
}

fn read(place: &Place) -> Result<String, String> {
    if !place.inside || !is_page(&place.name) || !place.path.is_file() {
        return Err(format!("{} is not a page of the project. Give a file such as index.html.", place.name));
    }
    let html = std::fs::read(&place.path).map_err(|_| format!("{} could not be read.", place.name))?;
    let html = String::from_utf8_lossy(&html).into_owned();
    match needs(&html, place.path.parent().unwrap_or(&place.path)) {
        Some(what) => Err(format!("{} can't be opened by itself, because it needs {what}. Check it with the run tool.", place.name)),
        None => Ok(html),
    }
}

/// Match local references relative to the page, including query strings and quoted paths with spaces.
fn uses(name: &str, html: &str, parts: &BTreeSet<String>) -> bool {
    static REF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)(?:["'`]([^"'`\r\n]+?\.(?:m?js|css|json))(?:[?#][^"'`]*)?["'`]|(?:src|href)\s*=\s*([^"'\s>?#]+))"#).unwrap());
    let Some(base) = url::Url::parse("https://project.invalid/").ok().and_then(|u| u.join(name).ok()) else { return false };
    REF.captures_iter(html).any(|c| {
        let Some(link) = c.get(1).or_else(|| c.get(2)) else { return false };
        let Ok(at) = base.join(link.as_str()) else { return false };
        at.origin() == base.origin() && super::page::plain(at.path().trim_start_matches('/')).is_some_and(|p| parts.contains(&p))
    })
}

/// Directly changed pages and other pages that share a changed dependency.
fn pages_of(root: &Path, changed: &BTreeSet<String>) -> Vec<String> {
    let (mut out, parts): (BTreeSet<_>, BTreeSet<_>) = changed.iter().cloned().partition(|c| is_page(c));
    let eligible = |path: &Path, part: Option<&str>| {
        let Ok(bytes) = std::fs::read(path) else { return false };
        let html = String::from_utf8_lossy(&bytes);
        part.is_none_or(|name| uses(name, &html, &parts)) && needs(&html, path.parent().unwrap_or(root)).is_none()
    };
    out.retain(|name| eligible(&root.join(name), None));
    if !parts.is_empty() {
        for (path, _) in walk(root, Some(6)).take(LOOKED).filter(|(p, dir)| !dir && is_page(&p.to_string_lossy())) {
            let name = super::place::slashes(path.strip_prefix(root).unwrap_or(&path));
            if !changed.contains(&name) && path.metadata().is_ok_and(|m| m.len() < BIGGEST) && eligible(&path, Some(&name)) {
                out.insert(name);
            }
        }
    }
    out.into_iter().collect()
}

fn cut(text: &str, letters: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= letters { text.into() } else { format!("{} …", text.chars().take(letters).collect::<String>()) }
}

/// A blocked request cannot explain away an independent error.
fn told(page: &str, scripted: bool, t: &Tried) -> (String, bool) {
    let mut out = vec![];
    let trouble: String = t.trouble.iter().map(|w| format!("\n- {w}")).collect();
    let outside = t.blocked.join(", ");
    let well = t.trouble.is_empty() && t.broke.is_none();
    if well && t.blocked.is_empty() {
        let did = if scripted { "" } else { " Its buttons and keys were pressed twice." };
        out.push(format!("{page} was opened, and nothing broke.{did}"));
    } else if !t.trouble.is_empty() {
        out.push(format!("{page} was opened, and this went wrong:{trouble}"));
    } else {
        out.push(format!("{page} was opened, but the check was incomplete."));
    }
    if !outside.is_empty() {
        out.push(format!("The offline test blocked {outside}. Report that limitation separately."));
    }
    if let Some(r) = &t.returned {
        out.push(format!("Your script returned: {}", cut(r, RETURNED)));
    }
    if let Some(b) = &t.broke {
        out.push(format!("Your script broke off: {}. The mistake can be in the script or in the page.", cut(b, RETURNED)));
    }
    if !t.seen.trim().is_empty() {
        out.push(format!("It shows: {}", cut(&t.seen, SEEN)));
    }
    match t.moves {
        Some(true) => out.push("Its drawing moves.".into()),
        Some(false) => out.push("Its drawing stood still at the end.".into()),
        None => {}
    }
    if !well {
        out.push("Repair it, then try it again.".into());
    } else if !scripted && t.blocked.is_empty() {
        out.push("This doesn't show whether it does what it should. Play it with script to see that.".into());
    }
    (out.join("\n"), well)
}

impl Session {
    /// Discover dependencies once per batch of writes. Trying one page never clears another.
    async fn refresh_pages(&self) {
        let changed = std::mem::take(&mut self.state().untried);
        if changed.is_empty() { return; }
        let root = self.folder.root.clone();
        let pages = tokio::task::spawn_blocking(move || pages_of(&root, &changed)).await.unwrap_or_default();
        let mut state = self.state();
        for name in pages {
            state.checks.insert(name, Check::Due);
        }
    }

    pub fn page_failed(&self, page: &str) -> bool {
        self.pages.failed.lock().unwrap().contains(&self.folder.root.join(page))
    }

    pub async fn check_for_play(&self, page: &str) -> Option<Check> {
        self.refresh_pages().await;
        let current = self.state().checks.get(page).copied();
        let failed = self.page_failed(page);
        match current {
            Some(Check::Failed) => current,
            _ if failed => Some(Check::Due),
            _ => current,
        }
    }

    pub async fn try_page(&self, page: &str, script: Option<String>) -> Result<(String, Value, Check), String> {
        self.refresh_pages().await;
        let place = self.folder.find(page)?;
        let html = read(&place)?;
        let scripted = script.is_some();
        let mut shown = json!({ "path": place.name });
        let Some(tried) = self.pages.open(self, &place.name, html, script).await else {
            shown["unopened"] = json!(true);
            self.state().checks.insert(place.name.clone(), Check::Unopened);
            return Ok((format!("{} could not be opened just now, so it is not known whether it works. Say so at the end.", place.name), shown, Check::Unopened));
        };
        let (said, well) = told(&place.name, scripted, &tried);
        let result = if !well { Check::Failed } else if tried.blocked.is_empty() { Check::Passed } else { Check::Offline };
        match result {
            Check::Failed => { self.pages.failed.lock().unwrap().insert(place.path.clone()); }
            Check::Passed => { self.pages.failed.lock().unwrap().remove(&place.path); }
            _ => {}
        }
        self.state().checks.insert(place.name, result);
        (shown["trouble"], shown["seen"]) = (json!(tried.trouble.iter().chain(&tried.broke).collect::<Vec<_>>()), json!(cut(&tried.seen, SEEN)));
        shown["played"] = json!(scripted);
        if !tried.blocked.is_empty() { shown["blocked"] = json!(tried.blocked); }
        if let Some(r) = &tried.returned {
            shown["returned"] = json!(cut(r, RETURNED));
        }
        Ok((said, shown, result))
    }
}

pub struct TryPage(pub Arc<Session>);

#[async_trait]
impl Tool for TryPage {
    fn deed(&self) -> Deed {
        Deed::Looked
    }
    fn spec(&self) -> ToolSpec {
        let inputs = json!({
            "page": { "type": "string", "description": "Its file, such as index.html" },
            "script": { "type": "string", "description": "JavaScript that plays the page and returns what you want to know, such as: await click('#start'); await press('ArrowUp'); await wait(500); return score" },
        });
        spec(TRY, "Opens a page or game of the project out of sight, and says what it shows and what goes wrong. With a script you check that it does what it should. Without one, all buttons and keys are pressed.", inputs, &["page"])
    }
    fn starting(&self, i: &Value) -> Value {
        json!({ "path": word(i, "page"), "itself": i["itself"] == true })
    }
    // after a repair the same is right again
    fn repeats(&self) -> bool {
        true
    }
    async fn run(&self, i: Value, _: &At<'_>) -> Outcome {
        let (mut begun, script) = (self.starting(&i), word(&i, "script"));
        let page = word(&i, "page");
        let (mut said, result) = match self.0.try_page(page, Some(script.to_string()).filter(|s| !s.is_empty())).await {
            Err(e) => (e, Check::Failed),
            Ok((said, shown, result)) => {
                if let (Some(b), Value::Object(more)) = (begun.as_object_mut(), shown) {
                    b.extend(more);
                }
                (said, result)
            }
        };
        let report = self.0.state().skipped.take_if(|(last, _)| last == page);
        if let Some((_, skipped)) = report {
            let count = skipped.len();
            let names = &skipped[..count.min(12)];
            begun["skipped"] = json!(names);
            begun["skippedCount"] = json!(count);
            let list = cut(&names.join(", "), 450);
            said.push_str(&format!("\nSkipped {count} of {} pages in the automatic check, including {list}. Use try_page to check the rest or say which were skipped.", count + MOST));
        }
        if result != Check::Passed || !begun["skipped"].is_null() { begun["incomplete"] = json!(true); }
        if result == Check::Failed { Outcome::failed(said, begun) } else { Outcome::done(said, begun) }
    }
    async fn missing(&self, _: &str) -> Option<Missing> {
        self.0.refresh_pages().await;
        let mut state = self.0.state();
        let pages: Vec<_> = state.checks.iter_mut().filter(|(_, c)| **c == Check::Due).map(|(name, c)| {
            *c = Check::Skipped;
            name.clone()
        }).collect();
        if pages.is_empty() { return None; }
        if pages.len() > MOST {
            state.skipped = Some((pages[MOST - 1].clone(), pages[MOST..].to_vec()));
        }
        let inputs = pages.iter().take(MOST).map(|p| json!({ "page": p, "itself": true })).collect();
        Some(Missing::Use(inputs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn the_pages_a_change_belongs_to_are_found() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for (name, words) in [
            ("index.html", "<script src=\"js/game.js\"></script>"),
            ("about.html", "<p>Hello"),
            ("templates/list.html", "{% for a in b %}<script src=game.js>"),
            ("app/index.html", "<script type=module src=/src/main.js>"),
            ("app/package.json", "{ \"devDependencies\": { \"vite\": \"^7\" } }"),
            ("web/index.html", "<div id=root></div><script type=\"module\" src=\"/src/main.tsx\"></script>"),
        ] {
            fs::create_dir_all(root.join(name).parent().unwrap()).unwrap();
            fs::write(root.join(name), words).unwrap();
        }
        let of = |changed: &[&str]| pages_of(root, &changed.iter().map(|c| c.to_string()).collect());
        assert_eq!(of(&["js/game.js"]), ["index.html"]);
        assert_eq!(of(&["about.html", "js/game.js"]), ["about.html", "index.html"]);
        assert!(of(&["src/main.js", "app/index.html", "web/index.html", "templates/list.html", "gone.html", "data.json"]).is_empty());
        assert!(uses("nested/index.html", r#"<script src="../js/game.js?v=1"></script>"#, &BTreeSet::from(["js/game.js".to_string()])));
        assert!(!uses("nested/index.html", r#"<script src="game.js"></script>"#, &BTreeSet::from(["js/game.js".to_string()])));
        assert!(matters("a/b.JS") && matters("x.htm") && !matters("main.py") && !matters("README.md"));
    }

    #[test]
    fn the_model_hears_what_went_wrong_and_what_is_not_known() {
        let fine = Tried { seen: "Score: 0".into(), moves: Some(false), ..Tried::default() };
        let (said, well) = told("game.html", false, &fine);
        assert!(well && said.contains("nothing broke. Its buttons") && said.contains("It shows: Score: 0") && said.contains("stood still") && said.contains("with script"), "{said}");
        let bad = Tried { trouble: vec!["x is not defined (game.js, line 3)".into()], ..Tried::default() };
        let (said, well) = told("game.html", false, &bad);
        assert!(!well && said.contains("\n- x is not defined (game.js, line 3)") && said.ends_with("Repair it, then try it again."), "{said}");
        // without the internet it can't be judged
        let (said, well) = told("map.html", false, &Tried { blocked: vec!["https://maps.example.com/a.js".into()], ..bad });
        assert!(!well && said.contains("offline test blocked") && !said.contains("nothing broke"), "{said}");
        let (said, _) = told("map.html", false, &Tried { blocked: vec!["a.png".into()], ..Tried::default() });
        assert!(said.contains("incomplete") && !said.contains("nothing broke"));
        let (said, well) = told("game.html", true, &Tried { returned: Some("{\"score\":3}".into()), ..Tried::default() });
        assert!(well && said.contains("returned: {\"score\":3}") && !said.contains("pressed"), "{said}");
        assert!(!told("game.html", true, &Tried { broke: Some("Nothing fits #go".into()), ..Tried::default() }).1);
    }
}
