//! What conversations of a project know of each other: nothing by itself, and what a model finds when it looks there.

mod common;
use common::boat::Boat;
use common::game::Game;
use common::*;
use prometheus_core::events::{Event, Phase};
use serde_json::{json, Value};

const FREE: &str = "openrouter::google/gemma-4-31b:free";
const FACT: &str = "For the game: Character A is blue and Character B is red.";
/// The pretend model repeats all it reads unless it is told what to write.
const ASK: &str = "What colors are Character A and Character B? Write this: Well.";

/// The last thing this app was asked.
fn sent(t: &Trial, app: &str) -> Value {
    t.world.state.questions(app).last().unwrap().clone()
}

/// What the model reads with the last question.
fn question(b: &Value) -> String {
    b["messages"].as_array().unwrap().iter().rfind(|m| m["role"] == "user").unwrap()["content"].as_str().unwrap().into()
}

fn tool<'a>(b: &'a Value, name: &str) -> Option<&'a Value> {
    b["tools"].as_array()?.iter().find(|t| t["function"]["name"] == name)
}

fn search(inputs: Value) -> String {
    format!("Use: search_conversations {inputs}")
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_of_another_conversation_goes_along_by_itself() {
    let g = Game::new().await;
    let a = g.with(QWEN, false, FACT).await;
    g.t.done(&a).await;
    for words in [ASK, "Correction: Character A is now green. Write this: Well."] {
        let b = g.with(QWEN, false, words).await;
        g.t.done(&b).await;
        let read = sent(&g.t, "strata");
        assert!(question(&read).ends_with(words) && !read["messages"].to_string().contains("is blue"), "{read}");
        // it can look there, and is told when
        let about = tool(&read, "search_conversations").unwrap()["function"]["description"].as_str().unwrap();
        assert!(about.contains("Only for when the person asks about another conversation"), "{about}");
    }
}

/// Whose words the screen says are read, each time the model of this chat begins to read.
fn told_of(t: &Trial, chat: &str) -> Vec<Vec<String>> {
    t.events.lock().unwrap().iter().filter_map(|e| match e {
        Event::Phase { chat_id, phase: Phase::Reading, from, .. } if chat_id == chat => Some(from.clone()),
        _ => None,
    }).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_screen_hears_whose_words_are_read() {
    let g = Game::new().await;
    let b = g.with(QWEN, false, "Write this: The hero is red.").await;
    g.t.done(&b).await;
    g.t.call("change_chat", json!({ "id": b, "title": "Hero looks" })).await;
    let a = g.with(QWEN, false, &format!("Use: tell_conversations {}", json!({ "message": "The hero is green now.", "names": ["Hero looks"] }))).await;
    g.t.done(&a).await;
    assert!(told_of(&g.t, &a).iter().all(Vec::is_empty) && !told_of(&g.t, &a).is_empty());
    g.t.ask(Some(&b), QWEN, "What colour is the hero? leisurely Write this: Well.").await;
    // also a screen that opens the chat meanwhile
    wait_for("the words", async || g.t.chat(&b).await["running"]["from"] == json!([a])).await;
    // once it writes, it has read them
    wait_for("its first word", async || {
        let c = g.t.chat(&b).await;
        let wrote = c["messages"][3]["body"] != "";
        assert!(!wrote || c["running"].is_null() || c["running"]["from"] == json!([]), "{c}");
        wrote
    }).await;
    g.t.done(&b).await;
    assert_eq!(told_of(&g.t, &b).last().unwrap(), &[a]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_local_model_reads_nothing_twice() {
    let g = Game::new().await;
    let a = g.with(QWEN, false, FACT).await;
    g.t.done(&a).await;
    let b = g.with(QWEN, false, ASK).await;
    g.t.done(&b).await;
    let first = sent(&g.t, "strata");
    // a new conversation begins, and one gets another name
    let c = g.with(QWEN, false, "Something else altogether").await;
    g.t.done(&c).await;
    g.t.call("change_chat", json!({ "id": c, "title": "Another name" })).await;
    g.t.ask(Some(&b), QWEN, "And which color do both characters share?").await;
    g.t.done(&b).await;
    let second = sent(&g.t, "strata");
    assert_eq!(first["tools"], second["tools"]);
    let (first, second) = (first["messages"].as_array().unwrap(), second["messages"].as_array().unwrap());
    assert_eq!(first[..], second[..first.len()]);
}

/// What the tool brings back for these words, in a new conversation.
async fn looks(g: &Game, model: &str, words: &str) -> String {
    let chat = g.with(model, false, &search(json!({ "words": words }))).await;
    let m = g.t.done(&chat).await;
    // what it asked is in no other conversation the next time
    g.t.call("delete_chat", json!({ "id": chat })).await;
    m["body"].as_str().unwrap().into()
}

#[tokio::test(flavor = "multi_thread")]
async fn models_online_only_find_what_was_online() {
    let g = Game::new().await;
    g.t.connect_online().await;
    let a = g.with(QWEN, false, FACT).await;
    g.t.done(&a).await;
    let online = g.with(FREE, false, "The music for the characters is slow.").await;
    g.t.done(&online).await;
    let read = looks(&g, FREE, "characters").await;
    assert!(read.contains("music for the characters is slow") && !read.contains("is blue"), "{read}");
    // a local model writes in that conversation, and from then on it stays here
    g.t.ask(Some(&online), QWEN, "And the drums?").await;
    g.t.done(&online).await;
    let read = looks(&g, FREE, "characters").await;
    assert!(!read.contains("characters is slow") && !read.contains("is blue"), "{read}");
}

#[tokio::test(flavor = "multi_thread")]
async fn what_is_deleted_archived_or_elsewhere_is_not_found() {
    let g = Game::new().await;
    let a = g.with(QWEN, false, FACT).await;
    g.t.done(&a).await;
    let other = g.with(QWEN, false, "The music is slow.").await;
    g.t.done(&other).await;
    let words = "Character A blue";
    assert!(looks(&g, QWEN, words).await.contains("is blue"));
    for (there, gone) in [(json!({ "projectId": g.project }), json!({ "projectId": "" })), (json!({ "archived": false }), json!({ "archived": true }))] {
        for (change, found) in [(gone, false), (there, true)] {
            let mut change = change.clone();
            change["id"] = json!(a);
            g.t.call("change_chat", change).await;
            assert_eq!(looks(&g, QWEN, words).await.contains("is blue"), found);
        }
    }
    g.t.call("delete_chat", json!({ "id": a })).await;
    assert!(!looks(&g, QWEN, words).await.contains("is blue"));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_person_can_turn_it_off() {
    let g = Game::new().await;
    let a = g.with(QWEN, false, FACT).await;
    g.t.done(&a).await;
    g.t.call("set", json!({ "key": "lookAcross", "value": false })).await;
    let b = g.with(QWEN, false, ASK).await;
    g.t.done(&b).await;
    assert!(tool(&sent(&g.t, "strata"), "search_conversations").is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_model_looks_for_words_or_reads_one_conversation() {
    let g = Game::new().await;
    let empty = g.with(QWEN, false, "hello").await;
    g.t.done(&empty).await;
    assert!(tool(&sent(&g.t, "strata"), "search_conversations").is_none(), "there is nothing to look in yet");
    let a = g.with(QWEN, false, "Let us plan the heroes").await;
    g.t.done(&a).await;
    // what the first conversation of a project was called until 1.43
    g.t.call("change_chat", json!({ "id": a, "title": "Main chat" })).await;
    // the fact is in the middle, and the last answer is about something else
    for q in [FACT, "How high can they jump?", "Write this: They jump two blocks high."] {
        g.t.ask(Some(&a), QWEN, q).await;
        g.t.done(&a).await;
    }
    let chat = g.with(QWEN, false, &search(json!({ "words": "the colours of character A" }))).await;
    let m = g.t.done(&chat).await;
    assert!(m["body"].as_str().unwrap().contains("Character A is blue"), "{}", m["body"]);
    assert_eq!((&m["steps"][0]["shown"]["names"][0], &m["steps"][0]["shown"]["chat"]), (&json!("Main chat"), &json!(a)));
    let read = async |inputs: Value| {
        g.t.ask(Some(&chat), QWEN, &search(inputs)).await;
        g.t.done(&chat).await
    };
    let whole = read(json!({ "name": "main chat" })).await;
    let body = whole["body"].as_str().unwrap();
    assert!(body.contains("- For the game: Character A") && body.contains("They jump two blocks high."), "{body}");
    assert!(read(json!({ "words": "blue", "name": "Main chat" })).await["body"].as_str().unwrap().contains("Character A is blue"));
    for listed in [json!({}), json!({ "words": "zebra" }), json!({ "name": "nobody" })] {
        let m = read(listed).await;
        assert!(m["body"].as_str().unwrap().contains("- \"Main chat\", 20"), "{m}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_with_a_folder_has_it_too() {
    let b = Boat::new().await;
    let about = |text: &str| json!({ "projectId": b.project, "text": text, "model": QWEN, "effort": "off" });
    let a = b.t.call("ask", about(FACT)).await["chat"]["id"].as_str().unwrap().to_string();
    b.t.done(&a).await;
    let c = b.t.call("ask", about(&search(json!({ "words": "blue" })))).await["chat"]["id"].as_str().unwrap().to_string();
    let m = b.t.done(&c).await;
    assert!(m["body"].as_str().unwrap().contains("Character A is blue"), "{m}");
    assert_eq!((&m["steps"][0]["tool"], &m["steps"][0]["state"]), (&json!("search_conversations"), &json!("done")));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_branch_does_not_find_itself() {
    let g = Game::new().await;
    let a = g.with(QWEN, false, FACT).await;
    let first = g.t.done(&a).await;
    let branch = g.t.call("branch", json!({ "id": first["id"] })).await["chat"]["id"].as_str().unwrap().to_string();
    g.t.ask(Some(&branch), QWEN, &search(json!({ "words": "Character A blue" }))).await;
    let m = g.t.done(&branch).await;
    assert!(m["body"].as_str().unwrap().contains("Nothing about"), "{m}");
}
