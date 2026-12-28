//! Making a game: it begins with a ready one, and the model plays it before its answer ends.

mod common;

use common::*;
use prometheus_core::events::Event;
use serde_json::{json, Value};

const START: &str = r#"start_game {"kind":"jump","look":"pixel","title":"Bee day"}"#;

fn swap(find: &str, put: &str) -> String {
    format!("```html\n<<<<<<< SEARCH\n{find}\n=======\n{put}\n>>>>>>> REPLACE\n```")
}

fn steps(m: &Value) -> Vec<(&str, &str)> {
    m["steps"].as_array().unwrap().iter().map(|s| (s["tool"].as_str().unwrap(), s["state"].as_str().unwrap())).collect()
}

fn offered(q: &Value) -> Vec<&str> {
    q["tools"].as_array().into_iter().flatten().map(|t| t["function"]["name"].as_str().unwrap()).filter(|n| n.contains("game")).collect()
}

/// Answers for the screen, and returns the answer it was asked to play and with which script.
async fn play(t: &Trial, n: usize, played: Value) -> (String, Option<String>) {
    let asked = || t.events.lock().unwrap().iter().filter_map(|e| if let Event::TryGame { ask, body, script, .. } = e { Some((ask.clone(), body.clone(), script.clone())) } else { None }).nth(n);
    wait_for("a game to play", async || asked().is_some()).await;
    let (ask, body, script) = asked().unwrap();
    let mut said = played;
    said["ask"] = json!(ask);
    t.call("game_tried", said).await;
    (body, script)
}

#[tokio::test]
async fn a_game_begins_with_a_ready_one_and_is_played_before_the_answer_ends() {
    let t = Trial::new(&["strata"]).await;
    let bad = swap("coinPoints: 99,", "coinPoints: 5,");
    let id = t.ask(None, QWEN, &format!("Build me a jump and run with bees. Use: {START} Then say: {}\n\n{bad} || Now:\n\n{}", swap("  lives: 3,", "  lives: 5,"), swap("  coinPoints: 10,", "  coinPoints: 5,"))).await;
    let (body, script) = play(&t, 0, json!({ "tried": { "trouble": [], "blocked": [], "seen": "{\"things\":{\"bee\":1}}", "moves": true }, "missed": ["coinPoints: 99,"] })).await;
    // the ready game stands in the answer as if the model had written it, with its look and its name
    assert!(body.starts_with("Let me look.") && body.contains("```html\n<!doctype html>") && body.contains("look: 'pixel'") && body.contains("<title>Bee day</title>") && body.contains(&bad), "{body}");
    assert_eq!(script, None);
    let (body, _) = play(&t, 1, json!({ "tried": { "trouble": [] }, "missed": [] })).await;
    assert!(body.trim_end().ends_with(&swap("  coinPoints: 10,", "  coinPoints: 5,")), "{body}");
    let m = t.done(&id).await;
    assert_eq!(steps(&m), [("start_game", "done"), ("try_game", "failed"), ("try_game", "done")], "{m}");
    assert_eq!((&m["state"], &m["steps"][1]["shown"]["trouble"]), (&json!("done"), &json!(["coinPoints: 99,"])));

    let all = t.world.state.questions("strata");
    assert_eq!(offered(&all[0]), ["start_game", "try_game"]);
    // it reads the whole game and how the kit is used, once
    let read = all[1]["messages"].to_string();
    assert!(read.contains("const LEVELS = [") && read.contains("Pictures, by these names:"), "{read}");
    assert_eq!(read.matches("Pictures, by these names:").count(), 1);
    let told = all.iter().rev().find(|q| q["messages"].to_string().contains("Not done yet.")).unwrap()["messages"].to_string();
    assert!(told.contains("These changes were left out") && told.contains("- coinPoints: 99,"), "{told}");

    // the next wish: the kit is known from the start, and the game is there as it was written
    t.ask(Some(&id), QWEN, "Make the bees slower").await;
    t.done(&id).await;
    let all = t.world.state.questions("strata");
    let next = all.iter().rev().find(|q| q["messages"].to_string().contains("Make the bees slower") && q["tools"].is_array()).unwrap();
    assert_eq!(offered(next), ["try_game"]);
    let read = next["messages"].to_string();
    assert!(read.contains("Pictures, by these names:") && read.contains("The ready game stands in the answer.") && read.matches("const LEVELS = [").count() == 1, "{read}");
}

#[tokio::test]
async fn a_model_plays_a_game_itself_and_sees_it_when_it_can() {
    let t = Trial::new(&["strata"]).await;
    let picture = "data:image/jpeg;base64,/9j/4AAQ";
    let id = t.ask(None, QWEN, &format!("A small game please. Use: {START} Then say: Have fun.")).await;
    t.done(&id).await;
    // right after it began one, it can only write
    let all = t.world.state.questions("strata");
    assert_eq!(all.iter().map(|q| q["tool_choice"].as_str().unwrap_or("")).collect::<Vec<_>>()[..2], ["", "none"], "{all:?}");
    t.ask(Some(&id), QWEN, r#"Is the game fine? Use: try_game {"script":"await press('Space'); return look()"} Then say: It is fine."#).await;
    let (_, script) = play(&t, 0, json!({ "tried": { "returned": "{\"hero\":1}", "picture": picture } })).await;
    assert_eq!(script.as_deref(), Some("await press('Space'); return look()"));
    let m = t.done(&id).await;
    assert_eq!(m["steps"][0]["shown"]["returned"], "{\"hero\":1}");
    let sees = t.call("sources", json!({})).await.as_array().unwrap().iter().flat_map(|s| s["models"].as_array().unwrap().clone()).find(|m| m["key"] == QWEN).unwrap()["vision"] == true;
    let all = t.world.state.questions("strata").last().unwrap()["messages"].clone();
    let shown = all.as_array().unwrap().iter().filter(|m| m["role"] == "user" && m["content"].to_string().contains(picture)).count();
    assert_eq!(shown, usize::from(sees), "{all}");
}

#[tokio::test]
async fn other_chats_know_nothing_of_games() {
    let t = Trial::new(&["strata"]).await;
    let id = t.ask(None, QWEN, "Write a page about bees").await;
    t.done(&id).await;
    assert!(offered(&t.world.state.questions("strata")[0]).is_empty());
}

#[tokio::test]
async fn in_a_folder_the_game_is_a_page_with_the_kit_beside_it() {
    let t = Trial::new(&["strata"]).await;
    let folder = tempfile::tempdir().unwrap();
    let project = t.call("save_project", json!({ "name": "Bees" })).await["id"].as_str().unwrap().to_string();
    t.app.set_folder(&project, folder.path()).unwrap();
    let say = async |words: String| {
        let v = t.call("ask", json!({ "projectId": project, "text": words, "model": QWEN, "effort": "off" })).await;
        t.done(v["chat"]["id"].as_str().unwrap()).await
    };
    let m = say(format!("Build a jump and run game. Use: {START}")).await;
    assert_eq!(steps(&m)[0], ("start_game", "done"), "{m}");
    let read = |name: &str| std::fs::read_to_string(folder.path().join(name)).unwrap();
    assert!(read("index.html").contains("title: 'Bee day'"));
    assert_eq!(read("game-kit.js"), "// libraries/game-pictures.js;\n// libraries/game-kit.js");
    // its first page is tried like any other, and nobody opens it here
    assert!(steps(&m).contains(&("try_page", "done")), "{m}");
    let q = t.world.state.questions("strata");
    assert_eq!(offered(&q[0]), ["start_game"]);
    assert!(q[1]["messages"].to_string().contains("Do it in index.html with edit_file"));

    // what is there stays, and the kit is known now
    let m = say(format!("Build another game. Use: {START}")).await;
    assert_eq!(steps(&m)[0], ("start_game", "failed"));
    assert!(m["body"].as_str().unwrap().contains("index.html is there already"), "{m}");
    let q = t.world.state.questions("strata");
    assert!(q.last().unwrap()["messages"][0]["content"].as_str().unwrap().contains("Never open or change it."));
}
