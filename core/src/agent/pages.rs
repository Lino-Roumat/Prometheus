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
use std::path::Path;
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

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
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

/// The pages that use one of these files, or are one of them, and can be opened by themselves.
fn pages_of(root: &Path, changed: &BTreeSet<String>) -> Vec<String> {
    let (mut out, parts): (Vec<String>, Vec<&String>) = (changed.iter().filter(|c| is_page(c)).cloned().collect(), changed.iter().filter(|c| !is_page(c)).collect());
    let html = |name: &str| std::fs::read(root.join(name)).map(|h| String::from_utf8_lossy(&h).into_owned()).unwrap_or_default();
    if !parts.is_empty() {
        for (path, _) in walk(root, Some(6)).take(LOOKED).filter(|(p, dir)| !dir && is_page(&p.to_string_lossy())) {
            let name = super::place::slashes(path.strip_prefix(root).unwrap_or(&path));
            if !out.contains(&name) && path.metadata().is_ok_and(|m| m.len() < BIGGEST) && parts.iter().any(|p| html(&name).contains(file_name(p))) {
                out.push(name);
            }
        }
    }
    out.retain(|name| root.join(name).is_file() && needs(&html(name), root.join(name).parent().unwrap_or(root)).is_none());
    out.truncate(MOST);
    out
}

fn cut(text: &str, letters: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= letters { text.into() } else { format!("{} …", text.chars().take(letters).collect::<String>()) }
}

/// What the model is told. False when something has to be repaired.
fn told(page: &str, scripted: bool, t: &Tried) -> (String, bool) {
    let mut out = vec![];
    let trouble: String = t.trouble.iter().map(|w| format!("\n- {w}")).collect();
    let outside = t.blocked.join(", ");
    let well = (t.trouble.is_empty() || !t.blocked.is_empty()) && t.broke.is_none();
    if t.trouble.is_empty() {
        let did = if scripted { "" } else { " Its buttons and keys were pressed twice." };
        out.push(format!("{page} was opened, and nothing broke.{did}"));
    } else {
        out.push(format!("{page} was opened, and this went wrong:{trouble}"));
    }
    if !outside.is_empty() {
        let maybe = if t.trouble.is_empty() { "" } else { ", so what went wrong may only come from that" };
        out.push(format!("It could not load {outside}, because the internet is closed in this test{maybe}."));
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
        // small models often forget something for the second round, and call it done when the start screen is back
        Some(false) if scripted => out.push("Its drawing stood still at the end. If this is a game, play on: after it is over, start it again, move, and look whether it moves again. Games often break there.".into()),
        Some(false) => out.push("Its drawing stood still at the end.".into()),
        None => {}
    }
    if !well {
        out.push("Repair it, then try it again.".into());
    } else if !scripted {
        out.push("This doesn't show whether it does what it should. Play it with script to see that.".into());
    }
    (out.join("\n"), well)
}

impl Session {
    /// Opens a page and says how it went, for the model and for the step. `Err` when it can't be opened by itself.
    pub async fn try_page(&self, page: &str, script: Option<String>) -> Result<(String, Value, bool), String> {
        let place = self.folder.find(page)?;
        let html = read(&place)?;
        self.state().untried.retain(|f| *f != place.name && !html.contains(file_name(f)));
        let scripted = script.is_some();
        let mut shown = json!({ "path": place.name });
        let Some(tried) = self.pages.open(self, &place.name, html, script).await else {
            shown["unopened"] = json!(true);
            return Ok((format!("{} could not be opened just now, so it is not known whether it works. Say so at the end.", place.name), shown, true));
        };
        let (said, well) = told(&place.name, scripted, &tried);
        (shown["trouble"], shown["seen"]) = (json!(tried.trouble.iter().chain(&tried.broke).collect::<Vec<_>>()), json!(cut(&tried.seen, SEEN)));
        shown["played"] = json!(scripted);
        if let Some(r) = &tried.returned {
            shown["returned"] = json!(cut(r, RETURNED));
        }
        Ok((said, shown, well))
    }

    /// Whether this page is different since it was tried last.
    pub fn untried(&self, page: &str) -> bool {
        let changed = self.state().untried.clone();
        !changed.is_empty() && (changed.contains(page) || pages_of(&self.folder.root, &changed).iter().any(|p| p == page))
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
        match self.0.try_page(word(&i, "page"), Some(script.to_string()).filter(|s| !s.is_empty())).await {
            Err(e) => Outcome::failed(e, begun),
            Ok((said, shown, well)) => {
                if let (Some(b), Value::Object(more)) = (begun.as_object_mut(), shown) {
                    b.extend(more);
                }
                if well { Outcome::done(said, begun) } else { Outcome::failed(said, begun) }
            }
        }
    }
    async fn missing(&self, _: &str) -> Option<Missing> {
        // each change is looked at once, so a model that leaves it as it is comes to its end
        let changed = std::mem::take(&mut self.0.state().untried);
        if changed.is_empty() {
            return None;
        }
        let root = self.0.folder.root.clone();
        let pages = tokio::task::spawn_blocking(move || pages_of(&root, &changed)).await.unwrap_or_default();
        (!pages.is_empty()).then(|| Missing::Use(pages.into_iter().map(|p| json!({ "page": p, "itself": true })).collect()))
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
        assert!(well && said.contains("may only come from that"), "{said}");
        let (said, well) = told("game.html", true, &Tried { returned: Some("{\"score\":3}".into()), ..Tried::default() });
        assert!(well && said.contains("returned: {\"score\":3}") && !said.contains("pressed"), "{said}");
        assert!(told("game.html", true, &fine).0.contains("start it again") && !told("game.html", false, &fine).0.contains("start it again"));
        assert!(!told("game.html", true, &Tried { broke: Some("Nothing fits #go".into()), ..Tried::default() }).1);
    }
}
