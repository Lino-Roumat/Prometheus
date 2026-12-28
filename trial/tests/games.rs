//! Making games: one to begin with, numbers from its sliders, and the kit in the folder of a project.

mod common;
use common::work::*;
use common::*;
use serde_json::{json, Value};

const GAME: &str = "Here is your game.\n\n```html Coin Hop\n<title>Coin Hop</title>\n<script src=\"game-kit.js\"></script>\n```";

fn first(model: Value) -> Value {
    json!({ "title": "Jumping game", "text": "/make-a-game Start with the jumping game.", "said": GAME, "model": model, "effort": "off" })
}

#[tokio::test]
async fn a_game_to_begin_with_is_there_without_asking_a_model() {
    let t = Trial::new(&["strata"]).await;
    let made = t.call("ready", first(json!(QWEN))).await;
    let chat = made["chat"]["id"].as_str().unwrap();
    assert_eq!((&made["chat"]["title"], &made["chat"]["model"], &made["running"]), (&json!("Jumping game"), &json!(QWEN), &Value::Null));
    let answer = &made["messages"][1];
    assert_eq!((&answer["state"], &answer["model"], &answer["body"]), (&json!("done"), &Value::Null, &json!(GAME)));
    assert_eq!(made["messages"][0]["skill"]["name"], "make-a-game", "{made}");
    assert!(t.world.state.questions("strata").is_empty());
    assert_eq!(t.call("creations", json!({ "from": 0 })).await["chats"][0]["chatId"], json!(chat));

    // the model that goes on with it knows the game, and how the kit is used
    t.ask(Some(chat), QWEN, "Make the hero a frog").await;
    t.done(chat).await;
    let asked = t.world.state.questions("strata").pop().unwrap();
    let tools: Vec<&str> = asked["tools"].as_array().unwrap().iter().map(|t| t["function"]["name"].as_str().unwrap()).collect();
    for no in ["change_in_prometheus", "more_tools", "use_skill"] {
        assert!(!tools.contains(&no), "it is the game that changes: {tools:?}");
    }
    assert!(tools.contains(&"ask_person"));
    let asked = asked.to_string();
    assert!(asked.contains("Coin Hop") && asked.contains("makeGame"), "{asked}");

    // numbers from the sliders come after it
    let kept = t.call("ready", json!({ "chatId": chat, "text": "Keep these numbers", "said": "Done.", "model": QWEN })).await;
    let bodies: Vec<&str> = kept["messages"].as_array().unwrap().iter().map(|m| m["body"].as_str().unwrap()).collect();
    assert_eq!((bodies.len(), bodies[4], bodies[5]), (6, "Keep these numbers", "Done."));
}

#[tokio::test]
async fn a_game_can_be_begun_before_there_is_a_model() {
    let t = Trial::new(&[]).await;
    let made = t.call("ready", first(Value::Null)).await;
    assert_eq!((&made["chat"]["model"], &made["messages"][1]["body"]), (&Value::Null, &json!(GAME)));
    for no in [json!({ "text": "x", "said": "y" }), json!({ "title": "x", "text": " ", "said": "y" }), json!({ "title": "x", "text": "y", "said": "" })] {
        assert_eq!(t.code("ready", no).await, "bad_request");
    }
    assert_ne!(t.try_call("ready", json!({ "chatId": "nobody", "text": "x", "said": "y" })).await.map_err(|p| p.code).unwrap_err(), "");
}

#[tokio::test]
async fn nothing_comes_between_a_question_and_its_answer() {
    let t = Trial::new(&["strata"]).await;
    let chat = t.ask(None, QWEN, "slow").await;
    assert_eq!(t.code("ready", json!({ "chatId": chat, "text": "x", "said": "y" })).await, "still_answering");
    t.call("stop", json!({ "id": chat })).await;
}

/// Asked to draw a level, a small model never stopped writing empty rows.
#[tokio::test]
async fn the_same_line_without_an_end_is_stopped() {
    let t = Trial::new(&["strata"]).await;
    let chat = t.ask(None, QWEN, "endless").await;
    let m = t.done(&chat).await;
    assert_eq!((&m["state"], &m["problem"]["code"]), (&json!("done"), &json!("in_circles")), "{}", m["problem"]);
    let rows = m["body"].as_str().unwrap().lines().count();
    assert!((100..3000).contains(&rows), "{rows}");
}

#[tokio::test]
async fn a_page_in_a_project_gets_the_kit_beside_it() {
    let w = Work::new(&[("README.md", "A game\n")]).await;
    let page = "<!doctype html>\n<title>Frog</title>\n<script src=\"game-kit.js\"></script>\n<script>makeGame({ levels: ['H'] })</script>\n";
    let m = w.all(&[("write_file", json!({ "path": "frog/index.html", "text": page }))]).await;
    // written, and then tried by itself
    assert_eq!(states(&m), ["done"; 2], "{m}");
    let kit = w.read("frog/game-kit.js").unwrap();
    assert!(kit.starts_with("/*!") && kit.contains("// libraries/phaser.js") && kit.contains("// libraries/game-kit.js"), "{}", &kit[..200]);
    assert!(m["body"].as_str().unwrap().contains("frog/game-kit.js"), "the model is told: {m}");
    assert_eq!(changes(&m), [("new", "frog/game-kit.js"), ("new", "frog/index.html")]);
    w.t.call("undo_changes", json!({ "id": m["id"], "edited": "ask" })).await;
    assert_eq!((w.read("frog/index.html"), w.read("frog/game-kit.js")), (None, None));
}
