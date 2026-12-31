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
    // it is the game that changes. Told to make the hero green, a small model asked which green
    assert_eq!(asked["tools"], Value::Null, "{asked}");
    let asked = asked.to_string();
    assert!(asked.contains("Coin Hop") && asked.contains("makeGame"), "{asked}");

    // numbers from the sliders come after it
    let kept = t.call("ready", json!({ "chatId": chat, "text": "Keep these numbers", "said": "Done.", "model": QWEN })).await;
    let bodies: Vec<&str> = kept["messages"].as_array().unwrap().iter().map(|m| m["body"].as_str().unwrap()).collect();
    assert_eq!((bodies.len(), bodies[4], bodies[5]), (6, "Keep these numbers", "Done."));
}

/// A game from before there was a kit, or one a model wrote without it.
#[tokio::test]
async fn a_game_without_the_kit_hears_of_the_ready_pictures() {
    let t = Trial::new(&["strata"]).await;
    let old = "Here it is.\n\n```html\n<canvas id=c></canvas><script>const pen = c.getContext('2d'); let score = 0; addEventListener('keydown', go)</script>\n```";
    let made = t.call("ready", json!({ "title": "Dungeon", "text": "Make a dungeon", "said": old, "model": QWEN, "effort": "off" })).await;
    let chat = made["chat"]["id"].as_str().unwrap();
    let asked = async |words: &str| {
        t.ask(Some(chat), QWEN, words).await;
        t.done(chat).await;
        t.world.state.questions("strata").pop().unwrap()["messages"].as_array().unwrap().last().unwrap()["content"].to_string()
    };
    let said = asked("Can the enemies look like skeletons?").await;
    assert!(said.contains("sprite is there already") && said.contains("pen.drawImage(sprite(") && said.contains("dragon") && said.ends_with("Can the enemies look like skeletons?\""), "{said}");
    assert!(asked("Make it faster").await.starts_with("\"Make it faster\\n\\n(This is the plan"));

    // in the project's files as well
    let project = t.call("save_project", json!({ "name": "Tiny RPG" })).await["id"].clone();
    let game = "<canvas id=c></canvas><script>const pen = c.getContext('2d'); let score = 0; addEventListener('keydown', go)</script>";
    let file = t.call("add_file", json!({ "name": "tiny-rpg.html", "mime": "text/plain", "size": game.len(), "text": game })).await["id"].clone();
    t.call("add_project_file", json!({ "id": project, "file": file })).await;
    let id = t.call("ask", json!({ "projectId": project, "text": "The hero should look like a knight", "model": QWEN, "effort": "off" })).await["chat"]["id"].as_str().unwrap().to_string();
    t.done(&id).await;
    assert!(t.world.state.questions("strata").iter().any(|q| q.to_string().contains("pen.drawImage(sprite(")));
}

/// The game of somebody who began before there was a kit, with words about something to hear.
#[tokio::test]
async fn a_game_without_the_kit_hears_of_the_ready_sounds() {
    let t = Trial::new(&["strata"]).await;
    let old = "Here it is.\n\n```html\n<canvas id=c></canvas>\n<script>\nlet gold = 0\naddEventListener('keydown', () => {\n  gold += 5\n})\n</script>\n```";
    let made = t.call("ready", json!({ "title": "Dungeon", "text": "Make a dungeon", "said": old, "model": QWEN, "effort": "off" })).await;
    let chat = made["chat"]["id"].as_str().unwrap();
    t.ask(Some(chat), QWEN, "I want to hear something when I find gold").await;
    t.done(chat).await;
    let asked = t.world.state.questions("strata").pop().unwrap()["messages"].as_array().unwrap().last().unwrap()["content"].as_str().unwrap().to_string();
    assert!(asked.contains("\ngold += 5\nbecomes\nsound('coin'); gold += 5\n") && asked.contains("I want to hear something when I find gold\n\n(This is the plan"), "{asked}");
}

/// Without its command, a small model wrote a game of its own that never ended.
#[tokio::test]
async fn plain_words_for_a_game_bring_the_kit() {
    let t = Trial::new(&["strata"]).await;
    let chat = t.ask(None, QWEN, "Make me a dungeon game with skeletons.").await;
    let m = t.done(&chat).await;
    assert_eq!(t.chat(&chat).await["messages"][0]["skill"]["name"], "make-a-game", "{m}");
    assert!(t.world.state.questions("strata").iter().any(|q| q.to_string().contains("game-kit.js")));
    let chat = t.ask(None, QWEN, "What is a good game?").await;
    t.done(&chat).await;
    assert_eq!(t.chat(&chat).await["messages"][0]["skill"], Value::Null);
}

/// The kit knows only running, jumping and boxes. With it, a rogue-lite came back without attacks and upgrades.
#[tokio::test]
async fn a_larger_game_is_written_without_the_kit_and_without_other_chats() {
    let t = Trial::new(&["strata"]).await;
    let page = "```html\n<canvas id=c></canvas><script>const pen = c.getContext('2d'); let score = 0; addEventListener('keydown', go)</script>\n```";
    let text = format!("Make me an action rogue-lite in the browser. It needs:\n1. three upgrades after each room\n\nWrite this: {page}");
    let chat = t.ask(None, QWEN, &text).await;
    t.done(&chat).await;
    let asked = |words: &str| t.world.state.questions("strata").into_iter().rfind(|q| q["messages"].as_array().unwrap().last().unwrap()["content"].to_string().contains(words)).unwrap();
    let first = asked("three upgrades");
    let words = first["messages"].to_string();
    assert!(words.contains("You write all of the code.") && !words.contains("game-kit.js") && !words.contains("starters/"), "{words}");
    // one looked for the game in the other chats, and took another one for its own
    assert!(!first["tools"].to_string().contains("_prometheus") && !first["tools"].to_string().contains("make-a-game"), "{}", first["tools"]);
    t.ask(Some(&chat), QWEN, "Can the enemies look like skeletons?").await;
    t.done(&chat).await;
    let change = asked("look like skeletons");
    assert!(!change["tools"].to_string().contains("_prometheus"), "{}", change["tools"]);
    // without the kit it hears of the ready pictures
    assert!(change["messages"].to_string().contains("pen.drawImage(sprite("), "{change}");

    // with the skill turned off as well
    let skill = t.call("skills", json!({})).await.as_array().unwrap().iter().find(|s| s["name"] == "make-a-game").unwrap()["id"].clone();
    t.call("change_skill", json!({ "id": skill, "on": false })).await;
    let chat = t.ask(None, QWEN, "Make me a card game with thorns").await;
    t.done(&chat).await;
    let off = asked("with thorns");
    assert!(!off.to_string().contains("You write all of the code.") && !off["tools"].to_string().contains("_prometheus"), "{off}");
    // other questions keep them
    let chat = t.ask(None, QWEN, "Which chats do I have?").await;
    t.done(&chat).await;
    assert!(asked("Which chats do I have?")["tools"].to_string().contains("_prometheus"));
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
    // one without the kit gets only the sounds
    let page = "<script src=\"ready-sounds.js\"></script><script>onclick = () => sound('coin')</script>";
    w.all(&[("write_file", json!({ "path": "bell/index.html", "text": page }))]).await;
    assert!(w.read("bell/ready-sounds.js").unwrap().contains("sound.make('meow'"));
    assert_eq!(w.read("bell/game-kit.js"), None);
}
