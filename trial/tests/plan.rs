//! Plan, check, repair: what must work is written down first, each point is really tried, what doesn't work goes back to
//! the model, and the best version stays. The screen is played here, see screens/plan.spec.ts for a real one.

mod common;
#[path = "plan/rollback.rs"]
mod rollback;
use common::*;
use prometheus_core::events::Event;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Duration;

const CHECKS: &str = "check({ point: 3, what: 'A card hurts the enemy', read: () => hp, act: async () => {}, want: 'falls' })\ncheck({ point: 4, what: 'The purse is kept', read: () => gold, act: async () => {}, want: 'rises', reopen: async () => {} })";
const ASKS: &str = "/build-game Make me a game. It needs:\n- A hand is shown\n- A turn can end\n- cards that hurt\n- a purse that is kept\n\n";

struct Play {
    t: Trial,
    seen: Mutex<usize>,
}

/// What Prometheus asked a screen.
#[derive(Debug)]
enum Asked {
    Made(String, String),
    Try { ask: String, script: Option<String>, kept: Option<BTreeMap<String, String>> },
}

/// A page that can be told from the others, with the checks a pretend model writes for it.
fn game(name: &str, checks: &str, again: &str) -> String {
    format!("<canvas id={name}></canvas><script>addEventListener('keydown', go)\n/*checks\n{checks}\n*//*again\n{again}\n*/</script>")
}
fn proof(ok: bool, before: &str, after: &str) -> Value {
    json!({ "returned": json!({ "ok": ok, "before": before, "after": after }).to_string() })
}
fn broke_off(why: &str) -> Value {
    json!({ "returned": json!({ "broke": why, "at": "start" }).to_string() })
}
fn steps(m: &Value) -> Vec<(&str, &str)> {
    m["steps"].as_array().unwrap().iter().map(|s| (s["tool"].as_str().unwrap(), s["state"].as_str().unwrap())).collect()
}
/// The points of the list, and what is known about them.
fn list(m: &Value) -> Vec<(&str, Option<&str>)> {
    let plan = m["steps"].as_array().unwrap().iter().find(|s| s["tool"] == "plan").unwrap();
    plan["shown"]["points"].as_array().unwrap().iter().map(|p| (p["text"].as_str().unwrap(), p["is"].as_str())).collect()
}

impl Play {
    async fn new() -> Play {
        Play { t: Trial::new(&["strata"]).await, seen: Mutex::new(0) }
    }

    fn all(&self) -> Vec<Asked> {
        self.t.events.lock().unwrap().iter().filter_map(|e| match e {
            Event::Made { ask, body, .. } => Some(Asked::Made(ask.clone(), body.clone())),
            Event::TryPage { ask, script, kept, .. } => Some(Asked::Try { ask: ask.clone(), script: script.clone(), kept: kept.clone() }),
            _ => None,
        }).collect()
    }

    async fn next(&self) -> Asked {
        let n = { let mut seen = self.seen.lock().unwrap(); *seen += 1; *seen - 1 };
        if tokio::time::timeout(Duration::from_secs(12), wait_for("a question for the screen", async || self.all().len() > n)).await.is_err() {
            let chat = self.t.call("chats", json!({})).await[0]["id"].clone();
            panic!("nothing more was asked than {:?} in {}", self.all(), self.t.call("chat", json!({ "id": chat })).await["messages"]);
        }
        self.all().remove(n)
    }

    /// The screen finds this page in the answer, and plays it without finding anything. Returns the answer so far.
    async fn finds(&self, html: &str) -> String {
        let Asked::Made(ask, body) = self.next().await else { panic!("not asked for the pages: {:?}", self.all()) };
        self.t.call("creation_pages", json!({ "ask": ask, "pages": [{ "name": "game.html", "html": html }] })).await;
        body
    }
    async fn plays(&self, html: &str) -> String {
        let body = self.finds(html).await;
        let Asked::Try { ask, script: None, kept: None } = self.next().await else { panic!("not played: {:?}", self.all()) };
        self.answers(ask, json!({})).await;
        body
    }
    async fn answers(&self, ask: String, tried: Value) {
        self.t.call("page_tried", json!({ "ask": ask })).await;
        self.t.call("page_tried", json!({ "ask": ask, "tried": tried })).await;
    }

    /// The screen goes through one point. Returns the script, and what the page finds from before.
    async fn proves(&self, came: Value) -> (String, BTreeMap<String, String>) {
        let Asked::Try { ask, script: Some(script), kept: Some(kept) } = self.next().await else { panic!("no point to go through: {:?}", self.all()) };
        self.answers(ask, came.clone()).await;
        // it is tried once more, because it can have been bad luck
        let said = came["returned"].to_string();
        if said.contains("\\\"ok\\\":false") || said.contains("broke") {
            let Asked::Try { ask, script: Some(again), .. } = self.next().await else { panic!("not tried again: {:?}", self.all()) };
            assert_eq!(again, script);
            self.answers(ask, came).await;
        }
        (script, kept)
    }

    fn told(&self) -> String {
        let all = self.t.world.state.questions("strata");
        all.last().unwrap()["messages"].as_array().unwrap().last().unwrap()["content"].as_str().unwrap().to_string()
    }
}

fn answer(first: &str, told: &str) -> String {
    format!("{ASKS}Write this: Here it is.\n\n```html game.html\n{first}\n```\nwhen told\nRepaired.\n\n```html game.html\n{told}\n```")
}

#[tokio::test]
async fn each_point_is_tried_and_what_does_not_work_is_repaired() {
    let p = Play::new().await;
    let (bad, good) = (game("bad", CHECKS, "PAGE 3: play() asks for an id that no card has"), game("good", CHECKS, ""));
    let id = p.t.ask(None, QWEN, &answer("<canvas></canvas>", "<canvas id=good></canvas>")).await;
    p.plays(&bad).await;
    let first = p.t.world.state.questions("strata").into_iter().find(|q| q.to_string().contains("Verification checklist.")).unwrap().to_string();
    assert!(first.contains("1. A hand is shown") && first.contains("3. cards that hurt") && first.contains("4. a purse that is kept"), "{first}");
    let current = p.t.call("chat", json!({"id": id})).await;
    assert_eq!(list(&current["messages"][1]).iter().map(|p| p.0).collect::<Vec<_>>(), ["A hand is shown", "A turn can end", "cards that hurt", "a purse that is kept"]);
    let (script, kept) = p.proves(proof(false, "30", "30")).await;
    assert!(script.starts_with("return await prove(\ncheck({ point: 3") && kept.is_empty(), "{script}");
    // the page is closed and opened again with what it kept
    p.proves(json!({ "returned": json!({ "now": 5 }).to_string(), "kept": { "gold": "5" } })).await;
    let (script, kept) = p.proves(proof(true, "5", "5")).await;
    assert!(script.ends_with(", 5)") && kept["gold"] == "5", "{script}");

    p.plays(&good).await;
    let told = p.told();
    // the checks are not written anew
    p.proves(proof(true, "30", "24")).await;
    assert!(told.contains("Not done yet.") && told.contains("3. cards that hurt\n   Tried: A card hurts the enemy. Before: 30. After: 30.\n   Probably: play() asks for an id") && !told.contains("4. a purse"), "{told}");
    p.proves(proof(true, "5", "5")).await;
    let m = p.t.whole(&id).await;
    assert_eq!(steps(&m), [("plan", "done"), ("play_game", "done"), ("check_plan", "failed"), ("play_game", "done"), ("check_plan", "done")], "{m}");
    assert_eq!(list(&m)[2..], [("cards that hurt", Some("works")), ("a purse that is kept", Some("works"))]);
    // nobody wrote a check for the hand, so nobody says that it works
    assert_eq!(list(&m)[0].1, Some("unclear"));
    let saw = &m["steps"][2]["shown"];
    assert_eq!((&saw["works"], &saw["broken"], &saw["points"][2]["saw"][0]["after"]), (&json!(1), &json!(1), &json!("30")));
    assert!(m["body"].as_str().unwrap().contains("Repaired."), "{m}");
}

#[tokio::test]
async fn a_check_that_is_wrong_is_repaired_and_not_the_page() {
    let p = Play::new().await;
    let again = "```js\ncheck({ point: 3, what: 'Better', read: () => enemy.hp, act: async () => {}, want: 'falls' })\n```";
    let page = game("fine", CHECKS, again);
    let id = p.t.ask(None, QWEN, &answer("<canvas></canvas>", "never")).await;
    p.plays(&page).await;
    p.proves(broke_off("hp is not defined")).await;
    p.proves(proof(true, "5", "5")).await;
    let (script, _) = p.proves(proof(true, "30", "24")).await;
    assert!(script.contains("enemy.hp"), "{script}");
    let m = p.t.whole(&id).await;
    assert_eq!(steps(&m), [("plan", "done"), ("play_game", "done"), ("check_plan", "done")], "{m}");
    assert_eq!(list(&m)[2].1, Some("works"));
    let asked = p.t.world.state.questions("strata").last().unwrap().to_string();
    assert!(asked.contains("It broke off: hp is not defined (start)"), "{asked}");
}

#[tokio::test]
async fn what_nobody_confirms_is_no_mistake_of_the_page() {
    let p = Play::new().await;
    let page = game("fine", CHECKS, "PAGE 4: buy() forgets to save the purse");
    let id = p.t.ask(None, QWEN, &answer("<canvas></canvas>", "<canvas id=second></canvas>")).await;
    p.plays(&page).await;
    p.proves(proof(false, "30", "30")).await;
    p.proves(proof(false, "5", "0")).await;
    p.plays(&game("second", CHECKS, "")).await;
    let told = p.told();
    // the check nobody could confirm is written anew
    p.proves(proof(true, "5", "5")).await;
    p.proves(proof(true, "30", "24")).await;
    let m = p.t.whole(&id).await;
    assert!(told.contains("4. a purse that is kept") && !told.contains("3. cards that hurt"), "{told}");
    let first = m["steps"].as_array().unwrap().iter().find(|s| s["tool"] == "check_plan").unwrap();
    assert_eq!((&first["shown"]["points"][2]["is"], &first["shown"]["points"][3]["is"]), (&json!("unclear"), &json!("broken")));
    assert_eq!(list(&m)[2..], [("cards that hurt", Some("works")), ("a purse that is kept", Some("works"))], "{m}");
}

#[tokio::test]
async fn a_game_that_never_gets_that_far_is_broken() {
    let p = Play::new().await;
    let again = "PAGE 3: nobody fills the pile, so no card is dealt\n```js\ncheck({ point: 3, what: 'Again', read: () => hp, act: async () => {}, want: 'falls' })\n```";
    let id = p.t.ask(None, QWEN, &answer("<canvas></canvas>", "<canvas id=dealt></canvas>")).await;
    p.plays(&game("stuck", CHECKS, again)).await;
    p.proves(broke_off("This never came true: () => hand.length")).await;
    // this one only has a mistake of its own
    p.proves(broke_off("purse is not defined")).await;
    p.proves(broke_off("This never came true: () => pile.length")).await;
    p.plays(&game("dealt", CHECKS, "")).await;
    let told = p.told();
    p.proves(proof(true, "30", "24")).await;
    p.proves(proof(true, "5", "5")).await;
    let m = p.t.whole(&id).await;
    assert!(told.contains("The page never got that far. This never came true: () => pile.length") && told.contains("Probably: nobody fills the pile") && !told.contains("4. a purse"), "{told}");
    assert_eq!(list(&m)[2..], [("cards that hurt", Some("works")), ("a purse that is kept", Some("works"))], "{m}");
}

#[tokio::test]
async fn the_best_version_comes_back_and_the_list_stays_true() {
    let p = Play::new().await;
    let page = |name: &str| game(name, CHECKS, "PAGE 3: nothing happens\nPAGE 4: nothing is kept");
    let id = p.t.ask(None, QWEN, &answer("<canvas></canvas>", "<canvas id=worse></canvas>")).await;
    p.plays(&page("one")).await;
    p.proves(proof(false, "30", "30")).await;
    p.proves(proof(true, "5", "5")).await;
    // both repairs break the purse
    for name in ["two", "three"] {
        p.plays(&page(name)).await;
        p.proves(proof(false, "30", "30")).await;
        p.proves(proof(false, "5", "0")).await;
    }
    // both are gone from the answer. It was told to change nothing more, and does it anyway
    let body = p.plays(&page("four")).await;
    assert_eq!(body.matches("id=worse").count(), 1, "{body}");
    let told = p.told();
    p.proves(proof(false, "30", "30")).await;
    p.proves(proof(false, "5", "0")).await;
    let m = p.t.whole(&id).await;
    assert!(!m["body"].as_str().unwrap().contains("id=worse") && m["body"].as_str().unwrap().contains("Here it is."), "{m}");
    assert!(told.contains("the best version from before them is there again") && told.contains("- cards that hurt") && !told.contains("- a purse"), "{told}");
    assert_eq!(list(&m)[2..], [("cards that hurt", Some("broken")), ("a purse that is kept", Some("works"))], "{m}");
}

/// With room for the tools and the files, so that a chat gets a folder.
async fn with_files() -> Play {
    let p = Play::new().await;
    p.t.world.state.wide.store(32_768, std::sync::atomic::Ordering::Relaxed);
    p.t.call("sources", json!({})).await;
    p
}
fn edit(from: &str, to: &str) -> String {
    format!("edit_file {}", json!({ "path": "index.html", "old_text": format!("id={from}>"), "new_text": format!("id={to}>") }))
}

#[tokio::test(flavor = "multi_thread")]
async fn in_a_folder_the_files_of_the_best_version_come_back() {
    let p = with_files().await;
    let page = game("one", CHECKS, "PAGE 3: nothing happens\nPAGE 4: nothing is kept");
    let write = |path: &str, text: &str| format!("write_file {}", json!({ "path": path, "text": text }));
    let id = p.t.ask(None, QWEN, &format!("{ASKS}Use: {} when told {} then {} + {}", write("index.html", &page), edit("one", "two"), edit("two", "three"), write("more.js", "1"))).await;
    // it does both repairs at once, and then nothing more
    for (n, purse) in ["5", "0"].into_iter().enumerate() {
        // it is tried first, as any page of a folder
        let Asked::Try { ask, kept: None, .. } = p.next().await else { panic!("not tried: {:?}", p.all()) };
        p.answers(ask, json!({})).await;
        p.proves(proof(false, "30", "30")).await;
        p.proves(proof(n == 0, "5", purse)).await;
    }
    let m = p.t.whole(&id).await;
    let folder = std::path::PathBuf::from(p.t.chat(&id).await["chat"]["folder"].as_str().unwrap());
    assert!(std::fs::read_to_string(folder.join("index.html")).unwrap() == page && !folder.join("more.js").exists(), "{m}");
    assert_eq!(list(&m)[2..], [("cards that hurt", Some("broken")), ("a purse that is kept", Some("works"))], "{m}");
    assert!(p.told().contains("the best version from before them is there again"), "{}", p.told());
    // what the panel shows is that version too
    let versions = p.t.chat(&id).await["versions"].clone();
    assert_eq!(versions.as_array().unwrap().iter().rfind(|v| v["name"] == "index.html").unwrap()["content"], page.as_str());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_model_can_opt_into_checks_when_starting_a_build() {
    for (kind, wish, point) in [("app", "My plants need water.", "it says when"), ("game", "Make a quiet puzzle.", "tiles can be matched")] {
        let p = with_files().await;
        let page = game("one", "check({ point: 1, what: 'The requested result', read: () => 1, act: async () => {}, want: 'rises' })", "");
        let id = p.t.ask(None, QWEN, &format!("{wish} Points: {point}\nUse: start_building {} then write_file {}", json!({ "name": "work", "verify": kind }), json!({ "path": "index.html", "text": page }))).await;
        let Asked::Try { ask, kept: None, .. } = p.next().await else { panic!("not tried: {:?}", p.all()) };
        p.answers(ask, json!({})).await;
        p.proves(proof(true, "1", "2")).await;
        assert_eq!(list(&p.t.whole(&id).await), [(point, Some("works"))]);
    }
}

#[tokio::test]
async fn edited_requirements_are_context_only_for_an_unrelated_change() {
    let p = Play::new().await;
    let one = "check({ point: 1, what: 'A card hurts', read: () => hp, act: async () => {}, want: 'falls' })";
    let page = game("one", one, "");
    let id = p.t.ask(None, QWEN, &answer("<canvas></canvas>", "never")).await;
    p.finds(&page).await;
    let Asked::Try { ask, .. } = p.next().await else { panic!() };
    // while it is being made
    let m = p.t.call("chat", json!({ "id": id })).await["messages"][1].clone();
    let step = p.t.call("change_plan", json!({ "id": m["steps"][0]["id"], "points": ["  cards that hurt ", "", "a map"] })).await;
    assert_eq!(step["shown"]["points"].as_array().unwrap().iter().map(|p| p["text"].as_str().unwrap()).collect::<Vec<_>>(), ["cards that hurt", "a map"]);
    p.answers(ask, json!({})).await;
    p.proves(proof(true, "30", "24")).await;
    let m = p.t.whole(&id).await;
    assert_eq!(list(&m), [("cards that hurt", Some("works")), ("a map", Some("unclear"))]);
    assert_eq!(p.t.code("change_plan", json!({ "id": m["steps"][1]["id"], "points": [] })).await, "bad_request");

    // the planner sees both edited points, but only the shop is checked
    p.t.ask(Some(&id), QWEN, "/build-game Add a shop. Points: a shop opens | it sells\nWrite this: ```html game.html\n<canvas></canvas>\n```").await;
    p.finds(&page).await;
    let questions = p.t.world.state.questions("strata");
    assert!(questions.iter().any(|q| {
        let prompt = q.to_string();
        prompt.contains("Earlier requirements") && prompt.contains("1. cards that hurt") && prompt.contains("2. a map")
    }));
    let asked = questions.last().unwrap().to_string();
    let at = asked.rsplit_once("(Verification checklist.").unwrap().1;
    assert!(at.contains("1. a shop opens") && at.contains("2. it sells") && !at.contains("cards that hurt") && !at.contains("a map"), "{at}");
    let chat = p.t.call("chat", json!({ "id": id })).await;
    assert_eq!(list(&chat["messages"][3]), [("a shop opens", None), ("it sells", None)]);
    p.t.call("stop", json!({ "id": id })).await;
}

#[tokio::test]
async fn a_plain_question_gets_no_plan() {
    let p = Play::new().await;
    let id = p.t.ask(None, QWEN, "Write this: The tides.").await;
    assert_eq!(steps(&p.t.whole(&id).await), []);
    // and the smallest models get none, because their checks are unreliable
    assert_eq!(p.all().len(), 0);
}

#[tokio::test]
async fn complex_inline_game_tracks_real_checks_and_repairs_without_new_requests() {
    let p = Play::new().await;
    let question = answer("<canvas></canvas>", "<canvas id=good></canvas>").replace(ASKS, &format!("{ASKS}- a shop\n\n"));
    let id = p.t.ask(None, QWEN, &question).await;
    let page = |name| game(name, CHECKS.lines().next().unwrap(), "PAGE 3: play() asks for an id that no card has");
    p.finds(&page("bad")).await;
    let current = || async { p.t.call("chat", json!({ "id": id })).await["messages"][1].clone() };
    assert!(!steps(&current().await).iter().any(|s| s.0 == "to_do"));
    let Asked::Try { ask, .. } = p.next().await else { panic!() };
    p.answers(ask, json!({})).await;
    p.proves(proof(false, "30", "30")).await;
    p.finds(&page("better")).await;
    assert!(!steps(&current().await).iter().any(|s| s.0 == "to_do"));
    let Asked::Try { ask, .. } = p.next().await else { panic!() };
    p.answers(ask, json!({})).await;
    p.proves(proof(true, "30", "24")).await;
    let m = p.t.whole(&id).await;
    assert!(!steps(&m).iter().any(|s| s.0 == "to_do"));
    assert_eq!(list(&m)[2].1, Some("works"));
    assert_eq!(list(&m)[0].1, Some("unclear"));
    // One build, one check writer, one fault review and one repair. No planning round.
    let questions = p.t.world.state.questions("strata");
    assert_eq!(questions.iter().filter(|q| q["messages"].to_string().contains("Verification checklist.")).count(), 2);
    assert!(!questions.iter().any(|q| q["tools"].to_string().contains("to_do")));
}

#[tokio::test(flavor = "multi_thread")]
async fn build_tool_updates_do_not_ask_for_extra_rounds_or_leak_into_a_small_edit() {
    let p = with_files().await;
    let request = "/build-app Make me an app. It needs:\n- A timer\n- A history\n- A reset button\n\nUse: to_do {\"steps\":[\"Create the clock\",\"Store times\"]} + write_file {\"path\":\"clock.js\",\"text\":\"let time = 0\"} then to_do {\"done\":[1]}";
    let id = p.t.ask(None, QWEN, request).await;
    let m = p.t.whole(&id).await;
    let all = p.t.world.state.questions("strata");
    let offers = |q: &Value| q["tools"].to_string().matches("\"to_do\"").count();
    let builds = all.iter().filter(|q| offers(q) > 0).collect::<Vec<_>>();
    assert_eq!(builds.len(), 3, "{m}");
    assert!(builds.iter().all(|q| offers(q) == 1 && !q.to_string().contains("These steps of your list")));
    assert_eq!(m["steps"].as_array().unwrap().iter().filter(|s| s["tool"] == "to_do" && s["shown"]["began"] == true).count(), 1);
    let update = m["steps"].as_array().unwrap().iter().rfind(|s| s["tool"] == "to_do").unwrap();
    assert_eq!(update["shown"]["parts"][0]["done"], true);
    assert_eq!(update["shown"]["parts"][1]["done"], false);
    assert_eq!(update["shown"]["began"], false);
    p.t.ask(Some(&id), QWEN, "/build-app Change the timer color. Points: Timer is blue\nWrite this: Done.").await;
    let follow = p.t.whole(&id).await;
    assert_eq!(list(&follow), [("Timer is blue", None)]);
    assert!(!steps(&follow).iter().any(|s| s.0 == "to_do"));
    assert_eq!(offers(p.t.world.state.questions("strata").last().unwrap()), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn cloud_plans_and_checks_only_see_the_permitted_branch() {
    const ONLINE: &str = "openrouter::google/gemma-4-31b:free";
    let p = Play::new().await;
    let t = &p.t;
    t.connect_online().await;
    let id = t.ask(None, QWEN, "/build-app Make me an app. Points: PrivatePoint71\nWrite this: ```html old.html\n<canvas id=PrivateAnswer72></canvas>\n```").await;
    p.plays(&game("PrivateAnswer72", "", "")).await;
    assert_eq!(list(&t.whole(&id).await)[0].0, "PrivatePoint71");
    let page = game("PublicPage73", "", "");
    let ask = format!("/build-app Make me an app. Points: PublicPoint74\nWrite this: ```html game.html\n{page}\n```");
    t.ask(Some(&id), ONLINE, &ask).await;
    p.plays(&page).await;
    let reply = t.whole(&id).await;
    assert_eq!(list(&reply)[0].0, "PublicPoint74");
    t.ask(Some(&id), ONLINE, "/build-app Change the timer color. Points: Blue75\nWrite this: Done.").await;
    t.whole(&id).await;
    let attempts = t.world.state.online_attempts.lock().unwrap();
    let mut stages = [false; 3];
    for request in attempts.iter() {
        let body = request.to_string();
        assert!(!body.contains("PrivatePoint71") && !body.contains("PrivateAnswer72"), "{body}");
        let system = request["messages"][0]["content"].as_str().unwrap();
        stages[0] |= system.starts_with("Somebody asks") && body.contains("PublicPoint74");
        stages[1] |= system.starts_with("You test a page") && body.contains("PublicPage73");
        stages[2] |= system.starts_with("Somebody wants") && body.contains("PublicPoint74") && body.contains("Blue75");
    }
    assert_eq!(stages, [true; 3]);
}
