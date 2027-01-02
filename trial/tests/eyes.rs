//! Prometheus plays the games of an answer before it ends, has what is wrong repaired, and lets a model look at pictures
//! only when it can judge them. The screen is played here, see screens/eyes.spec.ts for a real one.

mod common;
use base64::{engine::general_purpose::STANDARD, Engine};
use common::*;
use prometheus_core::events::Event;
use serde_json::{json, Value};

const GAME: &str = "<canvas></canvas><script>addEventListener('keydown', go)</script>";
const BETTER: &str = "<canvas id=c></canvas><script>addEventListener('keydown', go)</script>";

struct Play {
    t: Trial,
    /// Events that were answered already.
    seen: std::sync::Mutex<usize>,
}

/// What Prometheus asked a screen.
#[derive(Debug, PartialEq)]
enum Asked {
    Made { ask: String, body: String, files: Vec<String> },
    Try { ask: String, html: String },
}

fn picture(n: u8) -> String {
    format!("data:image/jpeg;base64,{}", STANDARD.encode([0xff, 0xd8, n]))
}
fn fine() -> Value {
    json!({ "trouble": [], "shots": [picture(1), picture(2)] })
}
fn broken(trouble: &[&str], wrong: &[&str]) -> Value {
    json!({ "trouble": trouble, "wrong": wrong, "shots": [picture(3)] })
}
fn page(html: &str) -> Value {
    json!([{ "name": "game.html", "html": html }])
}
fn written(html: &str) -> String {
    format!("/check Write this: Here it is.\n\n```html game.html\n{html}\n```")
}
fn steps(m: &Value) -> Vec<(&str, &str)> {
    m["steps"].as_array().unwrap().iter().map(|s| (s["tool"].as_str().unwrap(), s["state"].as_str().unwrap())).collect()
}

impl Play {
    async fn new(apps: &[&str]) -> Play {
        Play { t: Trial::new(apps).await, seen: Default::default() }
    }

    fn all(&self) -> Vec<Asked> {
        self.t.events.lock().unwrap().iter().filter_map(|e| match e {
            Event::Made { ask, body, files, .. } => Some(Asked::Made { ask: ask.clone(), body: body.clone(), files: files.clone() }),
            Event::TryPage { ask, html, .. } => Some(Asked::Try { ask: ask.clone(), html: html.clone() }),
            _ => None,
        }).collect()
    }

    async fn next(&self) -> Asked {
        let n = { let mut seen = self.seen.lock().unwrap(); *seen += 1; *seen - 1 };
        if tokio::time::timeout(std::time::Duration::from_secs(12), wait_for("a question for the screen", async || self.all().len() > n)).await.is_err() {
            let chat = self.t.call("chats", json!({})).await[0]["id"].clone();
            panic!("nothing more was asked than {:?} in {}", self.all(), self.t.call("chat", json!({ "id": chat })).await["messages"]);
        }
        self.all().remove(n)
    }

    /// The screen finds these pages in the answer. Returns what it was given.
    async fn finds(&self, pages: Value) -> (String, Vec<String>) {
        let Asked::Made { ask, body, files } = self.next().await else { panic!("not asked for the pages: {:?}", self.all()) };
        self.t.call("creation_pages", json!({ "ask": ask, "pages": pages })).await;
        (body, files)
    }

    /// The screen plays a game. Returns the page.
    async fn plays(&self, tried: Value) -> String {
        let Asked::Try { ask, html } = self.next().await else { panic!("no page to play: {:?}", self.all()) };
        self.t.call("page_tried", json!({ "ask": ask })).await;
        self.t.call("page_tried", json!({ "ask": ask, "tried": tried })).await;
        html
    }

    /// What the model was told last, besides the question.
    fn told(&self, app: &str) -> String {
        let all = self.t.world.state.questions(app);
        all.last().unwrap()["messages"].as_array().unwrap().last().unwrap()["content"].to_string()
    }

    /// How often a model was asked about a picture.
    fn looks(&self) -> usize {
        self.t.world.state.questions("ollama").iter().filter(|q| q.to_string().contains("This is a picture of a small game")).count()
    }
}

#[tokio::test]
async fn a_game_is_played_and_repaired_before_its_answer_ends() {
    let p = Play::new(&["strata"]).await;
    let id = p.t.ask(None, QWEN, &format!("{}\nwhen told\nRepaired.\n\n```html game.html\n{BETTER}\n```", written(GAME))).await;
    let (body, files) = p.finds(page(GAME)).await;
    assert!(body.contains(GAME) && files.is_empty(), "{body}");
    assert_eq!(p.plays(broken(&["go is not defined"], &["The words \"Score\" can't be read."])).await, GAME);
    let (body, _) = p.finds(page(BETTER)).await;
    assert!(body.contains(GAME) && body.contains(BETTER), "all of the answer so far: {body}");
    let told = p.told("strata");
    assert!(told.contains("Not done yet.") && told.contains("- go is not defined") && told.contains("- The words") && told.contains("<<<<<<< SEARCH"), "{told}");
    p.plays(fine()).await;

    let m = p.t.done(&id).await;
    assert_eq!(steps(&m), [("play_game", "failed"), ("play_game", "done")], "{m}");
    assert!(m["body"].as_str().unwrap().contains(GAME) && m["body"].as_str().unwrap().contains("Repaired."), "{m}");
    let shown = &m["steps"][1]["shown"];
    assert_eq!((&shown["name"], &shown["trouble"], shown["shots"].as_array().unwrap().len()), (&json!("game.html"), &json!([]), 2));
    // the pictures are there for every screen, also in a copy of the chat, and go with it
    let shot = json!({ "id": shown["shots"][0] });
    assert_eq!(p.t.call("shot", shot.clone()).await, picture(1));
    let copy = p.t.call("branch", json!({ "id": m["id"] })).await;
    p.t.call("delete_chat", json!({ "id": id })).await;
    assert_eq!(p.t.call("shot", shot.clone()).await, picture(1));
    p.t.call("delete_chat", json!({ "id": copy["chat"]["id"] })).await;
    p.t.try_call("shot", shot).await.unwrap_err();
}

#[tokio::test]
async fn only_games_are_played_and_words_ask_no_screen() {
    let p = Play::new(&["strata"]).await;
    let id = p.t.ask(None, QWEN, "Write this: The tides.").await;
    p.t.done(&id).await;
    assert_eq!(p.all(), []);
    let id = p.t.ask(None, QWEN, &written("<h1>Tides</h1>")).await;
    p.finds(page("<h1>Tides</h1>")).await;
    let m = p.t.done(&id).await;
    assert_eq!((steps(&m), p.all().len()), (vec![], 1), "{m}");
}

#[tokio::test]
async fn a_change_that_has_no_place_is_written_again() {
    let p = Play::new(&["strata"]).await;
    let id = p.t.ask(None, QWEN, &format!("{}\nwhen told\nAgain.\n\n```html game.html\n{BETTER}\n```", written("<<<<<<< SEARCH\nlet x\n=======\nlet y\n>>>>>>> REPLACE"))).await;
    p.finds(json!([{ "name": "game.html", "html": GAME, "lost": "let x" }])).await;
    p.finds(page(BETTER)).await;
    let told = p.told("strata");
    assert!(told.contains("Not done yet. Your last change to game.html was not put in") && told.contains("let x"), "{told}");
    assert_eq!(p.plays(fine()).await, BETTER);
    let m = p.t.done(&id).await;
    assert_eq!(steps(&m), [("play_game", "failed"), ("play_game", "done")], "{m}");
    assert_eq!(m["steps"][0]["shown"]["lost"], true);
}

#[tokio::test]
async fn it_ends_when_a_game_stays_broken_and_the_person_hears_it() {
    let p = Play::new(&["strata"]).await;
    let id = p.t.ask(None, QWEN, &written(GAME)).await;
    for n in 1..=3 {
        p.finds(page(&format!("{GAME}{n}"))).await;
        p.plays(broken(&["go is not defined"], &[])).await;
    }
    p.finds(page(&format!("{GAME}3"))).await;
    let m = p.t.done(&id).await;
    assert_eq!(steps(&m), [("play_game", "failed"); 3], "{m}");
    let told = p.told("strata");
    assert!(told.contains("Don't change it any more now.") && !told.contains("repair it now"), "{told}");
    assert_eq!(m["state"], "done");
}

#[tokio::test]
async fn the_same_page_is_not_played_twice_and_no_screen_stops_nothing() {
    let p = Play::new(&["strata"]).await;
    let id = p.t.ask(None, QWEN, &written(GAME)).await;
    p.finds(page(GAME)).await;
    p.plays(broken(&["go is not defined"], &[])).await;
    p.finds(page(GAME)).await;
    assert_eq!(steps(&p.t.done(&id).await), [("play_game", "failed")]);

    // nobody says that they will open it
    let id = p.t.ask(None, QWEN, &written(BETTER)).await;
    p.finds(page(BETTER)).await;
    let m = p.t.done(&id).await;
    assert_eq!((steps(&m), &m["steps"][0]["shown"]["unopened"], &m["state"]), (vec![("play_game", "failed")], &json!(true), &json!("done")), "{m}");
}

#[tokio::test]
async fn a_game_among_the_files_of_a_project_is_played_when_it_changed() {
    let p = Play::new(&["strata"]).await;
    let project = p.t.call("save_project", json!({ "name": "Dungeon" })).await["id"].clone();
    let file = p.t.call("add_file", json!({ "name": "rpg.html", "mime": "text/plain", "size": GAME.len(), "text": GAME })).await["id"].clone();
    p.t.call("add_project_file", json!({ "id": project, "file": file })).await;
    let change = |from: &str, to: &str| format!("change_project_file {}", json!({ "name": "rpg.html", "old_text": from, "new_text": to }));
    let words = format!("/check Use: {} when told {}", change("<canvas>", "<canvas id=a>"), change("id=a", "id=b"));
    let id = p.t.call("ask", json!({ "projectId": project, "text": words, "model": QWEN, "effort": "off" })).await["chat"]["id"].as_str().unwrap().to_string();
    let made = |html: &str| json!([{ "name": "rpg.html", "html": html, "file": true }]);
    assert_eq!(p.finds(made(GAME)).await.1, [file.as_str().unwrap()]);
    p.plays(json!({ "blocked": ["https://example.com/hero.png"] })).await;
    p.finds(made(BETTER)).await;
    let told = p.told("strata");
    p.plays(fine()).await;
    let m = p.t.done(&id).await;
    assert_eq!(steps(&m), [("change_project_file", "done"), ("play_game", "failed"), ("change_project_file", "done"), ("play_game", "done")], "{m}");
    let asked = p.t.world.state.questions("strata");
    let all = asked.iter().map(|q| q.to_string()).collect::<String>();
    assert!(all.contains("Use change_project_file for it.") && all.contains("It wants https://example.com/hero.png from the internet"), "{told}");
}

#[tokio::test]
async fn a_model_that_can_judge_pictures_looks_once() {
    let p = Play::new(&["ollama"]).await;
    p.t.world.state.sees.lock().unwrap().wrong = Some("The knight stands in the ground.".into());
    let id = p.t.ask(None, GEMMA, &format!("{}\nwhen told\nRepaired.\n\n```html game.html\n{BETTER}\n```", written(GAME))).await;
    p.finds(page(GAME)).await;
    p.plays(fine()).await;
    p.finds(page(BETTER)).await;
    let told = p.told("ollama");
    p.plays(fine()).await;
    let m = p.t.done(&id).await;
    assert_eq!(steps(&m), [("play_game", "done"), ("look_at_game", "done"), ("play_game", "done")], "{m}");
    assert_eq!(m["steps"][1]["shown"]["found"], "The knight stands in the ground.");
    assert!(told.contains("You looked at pictures of game.html") && told.contains("The knight stands in the ground."), "{told}");
    // four known pictures, and two of the game
    assert_eq!(p.looks(), 6);

    // the test is not done again, and one good picture is enough
    p.t.world.state.sees.lock().unwrap().wrong = None;
    let id = p.t.ask(None, GEMMA, &written(GAME)).await;
    p.finds(page(GAME)).await;
    p.plays(fine()).await;
    let m = p.t.done(&id).await;
    assert_eq!((steps(&m), &m["steps"][1]["shown"]["found"], p.looks()), (vec![("play_game", "done"), ("look_at_game", "done")], &Value::Null, 7), "{m}");
}

#[tokio::test]
async fn a_model_that_sees_mistakes_everywhere_is_not_asked() {
    let p = Play::new(&["ollama"]).await;
    p.t.world.state.sees.lock().unwrap().blind = true;
    for (looks, all) in [(1, vec![("play_game", "done"), ("look_at_game", "done")]), (1, vec![("play_game", "done")])] {
        let id = p.t.ask(None, GEMMA, &written(GAME)).await;
        p.finds(page(GAME)).await;
        p.plays(fine()).await;
        let m = p.t.done(&id).await;
        assert_eq!((steps(&m), p.looks()), (all.clone(), looks), "{m}");
        if all.len() > 1 {
            assert_eq!((&m["steps"][1]["shown"]["able"], &m["steps"][1]["shown"]["found"]), (&json!(false), &Value::Null));
        }
    }
    // what it could do is nothing the person chose
    assert!(!p.t.call("start", json!({})).await["settings"].to_string().contains("eyes:"));
}

#[tokio::test]
async fn an_example_does_not_run_just_because_it_contains_a_game() {
    let p = Play::new(&["strata"]).await;
    let text = written(GAME).replacen("/check", "Explain /check.", 1);
    let id = p.t.ask(None, QWEN, &text).await;
    let m = p.t.done(&id).await;
    assert!(m["body"].as_str().unwrap().contains(GAME), "{m}");
    assert!(steps(&m).is_empty() && p.all().is_empty(), "{m}");
}
