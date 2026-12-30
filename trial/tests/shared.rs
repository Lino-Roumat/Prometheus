//! What conversations of a project know of each other: before each answer, and when a model looks there itself.

mod common;
use common::boat::Boat;
use common::game::{give, Game};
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
async fn what_was_said_in_one_conversation_goes_along_in_another() {
    let g = Game::new().await;
    let a = g.with(QWEN, false, FACT).await;
    g.t.done(&a).await;
    let b = g.with(QWEN, false, ASK).await;
    let m = g.t.done(&b).await;
    let read = question(&sent(&g.t, "strata"));
    assert!(read.contains("the person: \"For the game: Character A is blue and Character B is red.\"") && read.ends_with(ASK), "{read}");
    assert_eq!(m["found"][0]["chatId"], *a);
    assert_eq!(m["found"].as_array().unwrap().len(), 1);

    // nothing fits a greeting, and one that is there already is not told again
    g.with(QWEN, false, "hi").await;
    let hi = g.chats().await.into_iter().find(|c| c["title"] == "hi").unwrap()["id"].as_str().unwrap().to_string();
    assert_eq!(g.t.done(&hi).await["found"], json!([]));
    assert!(question(&sent(&g.t, "strata")).ends_with("hi") && !question(&sent(&g.t, "strata")).contains("Character"));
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
    let a = g.with(QWEN, false, FACT).await;
    g.t.done(&a).await;
    assert!(told_of(&g.t, &a).iter().all(Vec::is_empty) && !told_of(&g.t, &a).is_empty());
    let b = g.with(QWEN, false, "What colors are Character A and Character B? leisurely Write this: Well.").await;
    // also a screen that opens the chat meanwhile
    wait_for("the words", async || g.t.chat(&b).await["running"]["from"] == json!([a])).await;
    // once it writes, it has read them
    wait_for("its first word", async || {
        let c = g.t.chat(&b).await;
        let wrote = c["messages"][1]["body"] != "";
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
    let m = g.t.done(&b).await;
    assert_eq!(m["found"], json!([]), "it is in the conversation already");
    let second = sent(&g.t, "strata");
    assert_eq!(first["tools"], second["tools"]);
    let (first, second) = (first["messages"].as_array().unwrap(), second["messages"].as_array().unwrap());
    assert_eq!(first[..], second[..first.len()]);
    assert_eq!(second.iter().filter(|m| m["content"].as_str().unwrap().contains("is blue")).count(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn models_online_only_get_what_was_online() {
    let g = Game::new().await;
    g.t.connect_online().await;
    let a = g.with(QWEN, false, FACT).await;
    g.t.done(&a).await;
    let online = g.with(FREE, false, "The music for the characters is slow.").await;
    g.t.done(&online).await;
    let b = g.with(FREE, false, "Write this: What do we know of the characters and their music?").await;
    let m = g.t.done(&b).await;
    assert_eq!((m["found"].as_array().unwrap().len(), &m["found"][0]["chatId"]), (1, &json!(online)));
    let read = sent(&g.t, "online").to_string();
    assert!(read.contains("music for the characters is slow") && !read.contains("is blue"), "{read}");
    // the tool keeps to it as well
    g.t.ask(Some(&b), FREE, &search(json!({ "words": "Character A blue" }))).await;
    g.t.done(&b).await;
    assert!(!sent(&g.t, "online").to_string().contains("is blue"));
    // a local model writes in a conversation whose words went along before, and from then on they stay here
    g.t.ask(Some(&online), QWEN, "And the drums?").await;
    g.t.done(&online).await;
    g.t.ask(Some(&b), FREE, "Thanks").await;
    g.t.done(&b).await;
    let read = sent(&g.t, "online");
    assert!(read["messages"].as_array().unwrap().iter().filter(|m| m["role"] == "user").all(|m| !m["content"].as_str().unwrap().contains("characters is slow")), "{read}");
}

#[tokio::test(flavor = "multi_thread")]
async fn what_is_deleted_or_leaves_the_project_goes_along_no_more() {
    let g = Game::new().await;
    let a = g.with(QWEN, false, FACT).await;
    g.t.done(&a).await;
    let b = g.with(QWEN, false, ASK).await;
    g.t.done(&b).await;
    g.t.call("change_chat", json!({ "id": a, "projectId": "" })).await;
    g.t.ask(Some(&b), QWEN, "Say more. Write this: Well.").await;
    g.t.done(&b).await;
    assert!(!sent(&g.t, "strata").to_string().contains("is blue"));
    g.t.call("change_chat", json!({ "id": a, "projectId": g.project })).await;
    g.t.ask(Some(&b), QWEN, "Say even more. Write this: Well.").await;
    g.t.done(&b).await;
    assert!(sent(&g.t, "strata").to_string().contains("is blue"));
    g.t.call("delete_chat", json!({ "id": a })).await;
    g.t.ask(Some(&b), QWEN, ASK).await;
    assert_eq!(g.t.done(&b).await["found"], json!([]));
    assert!(!sent(&g.t, "strata").to_string().contains("is blue"));
    assert_eq!(g.t.chat(&b).await["messages"][1]["found"], json!([]));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_person_can_turn_it_off() {
    let g = Game::new().await;
    let a = g.with(QWEN, false, FACT).await;
    g.t.done(&a).await;
    let b = g.with(QWEN, false, ASK).await;
    g.t.done(&b).await;
    g.t.call("set", json!({ "key": "lookAcross", "value": false })).await;
    g.t.ask(Some(&b), QWEN, ASK).await;
    assert_eq!(g.t.done(&b).await["found"], json!([]));
    let asked = sent(&g.t, "strata");
    assert!(!asked["messages"].to_string().contains("is blue"));
    assert!(tool(&asked, "search_conversations").is_none());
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
    let c = b.t.call("ask", about(&format!("{ASK} {}", search(json!({ "words": "blue" }))))).await["chat"]["id"].as_str().unwrap().to_string();
    let m = b.t.done(&c).await;
    assert_eq!(m["found"][0]["chatId"], *a);
    assert_eq!((&m["steps"][0]["tool"], &m["steps"][0]["state"]), (&json!("search_conversations"), &json!("done")));
}

#[tokio::test(flavor = "multi_thread")]
async fn threads_get_it_and_branches_do_not_find_themselves() {
    let g = Game::new().await;
    let a = g.with(QWEN, false, FACT).await;
    let first = g.t.done(&a).await;
    let branch = g.t.call("branch", json!({ "id": first["id"] })).await["chat"]["id"].as_str().unwrap().to_string();
    g.t.ask(Some(&branch), QWEN, ASK).await;
    assert_eq!(g.t.done(&branch).await["found"], json!([]));
    // from outside, the two are one
    let main = g.say(&give(&[("Paint", "Draw Character A and Character B")])).await;
    g.answer(&main, json!({ "yes": true })).await;
    let thread = g.id("Paint").await;
    assert_eq!(g.t.done(&thread).await["found"].as_array().unwrap().len(), 1, "{}", question(&sent(&g.t, "strata")));
    assert_eq!(g.t.chat(&thread).await["messages"][1]["found"][0]["chatId"], *a);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_conversation_trusts_its_own_words_first() {
    let g = Game::new().await;
    let look = |on: bool| g.t.call("set", json!({ "key": "lookAcross", "value": on }));
    let knight = g.with(QWEN, false, "The knight learns Shield Bash in tier 20, for 300 coins.").await;
    g.t.done(&knight).await;
    look(false).await;
    let rogue = g.with(QWEN, false, "The rogue learns Backstab in tier 20, for 300 coins.").await;
    g.t.done(&rogue).await;
    look(true).await;
    let found = async |chat: Option<&str>, words: &str| {
        let id = match chat {
            Some(id) => {
                g.t.ask(Some(id), QWEN, words).await;
                id.to_string()
            }
            None => g.with(QWEN, false, words).await,
        };
        g.t.done(&id).await["found"].as_array().unwrap().iter().map(|f| f["excerpt"].as_str().unwrap().to_string()).collect::<Vec<_>>()
    };
    // both speak of tiers and coins, and the knight has nothing to do with this one
    assert_eq!(found(Some(&rogue), "Make tier 20 cost 400 coins.").await, Vec::<String>::new());
    assert_eq!(found(Some(&rogue), "And what does the knight learn in tier 20?").await, ["The knight learns Shield Bash in tier 20, for 300 coins."]);
    // but what the person decided elsewhere since then counts
    g.t.ask(Some(&knight), QWEN, "From now on tier 20 is 500 coins in the whole game.").await;
    g.t.done(&knight).await;
    assert_eq!(found(Some(&rogue), "How many coins is tier 20?").await, ["From now on tier 20 is 500 coins in the whole game."]);
    // a repair says what it is about, and an error has the same words everywhere
    let broken = "“Flowchart” doesn’t work. It says: Unexpected coins in tier 20.";
    assert!(!found(None, broken).await.is_empty());
    assert_eq!(found(None, &format!("{broken}\n\n```part Only “Flowchart”\n```")).await, Vec::<String>::new());
}

const COLOURS: &str = "What color are the characters?";

#[tokio::test(flavor = "multi_thread")]
async fn project_decisions_cross_wording_but_not_project_boundaries() {
    let g = Game::new().await;
    let a = g.with(QWEN, false, FACT).await;
    g.t.done(&a).await;
    for unrelated in ["The logo is brown.", "Should Character A be yellow?", "The heroes need a soundtrack."] {
        let c = g.with(QWEN, false, unrelated).await;
        g.t.done(&c).await;
    }
    let other = g.t.call("save_project", json!({ "name": "Second game" })).await;
    let foreign = g.t.call("ask", json!({ "projectId": other["id"], "text": "Character A is pink.", "model": QWEN, "effort": "off" })).await;
    g.t.done(foreign["chat"]["id"].as_str().unwrap()).await;
    for words in [
        "What colors are Character A and Character B?",
        COLOURS,
        "What hues did we pick for our heroes?",
        "De quelle couleur sont les personnages ?",
        "Remind me of the palette for Character A and Character B.",
    ] {
        let b = g.with(QWEN, false, words).await;
        let m = g.t.done(&b).await;
        let read = question(&sent(&g.t, "strata"));
        assert_eq!(m["found"].as_array().unwrap().len(), 1, "{read}");
        assert_eq!(m["found"][0]["chatId"], *a);
        assert!(read.contains("Character A is blue") && read.contains("Character B is red"), "{read}");
        assert!(!["pink", "yellow", "brown", "soundtrack"].iter().any(|w| read.contains(w)), "{read}");
    }
    let c = g.with(QWEN, false, "What color is Character C?").await;
    assert_eq!(g.t.done(&c).await["found"], json!([]));
    let change = g.with(QWEN, false, "Correction: Character A is now green.").await;
    g.t.done(&change).await;
    let b = g.with(QWEN, false, COLOURS).await;
    let m = g.t.done(&b).await;
    let read = question(&sent(&g.t, "strata"));
    assert_eq!(m["found"].as_array().unwrap().len(), 2, "{read}");
    assert_eq!(m["found"][0]["chatId"], *change);
    assert!(read.contains("now green") && read.contains("Character B is red") && !read.contains("is blue"), "{read}");
}

#[tokio::test(flavor = "multi_thread")]
async fn archived_decisions_leave_both_replayed_and_new_questions() {
    let g = Game::new().await;
    let a = g.with(QWEN, false, FACT).await;
    g.t.done(&a).await;
    let b = g.with(QWEN, false, ASK).await;
    g.t.done(&b).await;
    assert!(question(&sent(&g.t, "strata")).contains("is blue"));
    g.t.call("change_chat", json!({ "id": a, "archived": true })).await;
    g.t.ask(Some(&b), QWEN, "Say more. Write this: Well.").await;
    g.t.done(&b).await;
    assert!(!sent(&g.t, "strata")["messages"].to_string().contains("is blue"));
    let c = g.with(QWEN, false, COLOURS).await;
    assert_eq!(g.t.done(&c).await["found"], json!([]));
    g.t.call("change_chat", json!({ "id": a, "archived": false })).await;
    g.t.connect_online().await;
    let online = g.with(FREE, false, COLOURS).await;
    assert_eq!(g.t.done(&online).await["found"], json!([]));
    assert!(!sent(&g.t, "online").to_string().contains("is blue"));
    g.t.call("set", json!({ "key": "lookAcross", "value": false })).await;
    let local = g.with(QWEN, false, COLOURS).await;
    assert_eq!(g.t.done(&local).await["found"], json!([]));
    assert!(tool(&sent(&g.t, "strata"), "search_conversations").is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn separate_games_require_a_choice_not_a_correction() {
    let g = Game::new().await;
    for text in ["Game Forest: Character A is yellow.", "Game Ocean: Character A is blue."] {
        let a = g.with(QWEN, false, text).await;
        g.t.done(&a).await;
    }
    let b = g.with(QWEN, false, COLOURS).await;
    g.t.done(&b).await;
    let read = question(&sent(&g.t, "strata"));
    assert!(read.contains("Game Ocean") && read.contains("Game Forest") && read.contains("ask which one"), "{read}");
    assert!(!read.contains("yellow") && !read.contains("blue"), "{read}");
    let c = g.with(QWEN, false, "What color is Character A in Forest?").await;
    g.t.done(&c).await;
    let picked = question(&sent(&g.t, "strata"));
    assert!(picked.contains("yellow") && !picked.contains("blue"), "{picked}");
}

#[tokio::test]
async fn new_wording_after_restart_and_archiving_one_game() {
    let mut g = Game::new().await;
    g.t.call("set", json!({"key":"memory","value":false})).await;
    g.t.call("write_fact", json!({"kind":"you","text":"Never send this secret phrase."})).await;
    let a = g.with(QWEN, false, "Game Dawn: Avatar Nova wears indigo.").await;
    g.t.done(&a).await;
    let b = g.with(QWEN, false, "Game Dusk: Player Nova uses amber.").await;
    g.t.done(&b).await;
    g.t.app.close().await;
    let Trial { app, folder, world, events } = g.t;
    drop(app);
    let app = open(folder.path(), &world, &events);
    g.t = Trial { app, folder, world, events };
    g.t.call("sources", json!({})).await;
    let ask = "Which tint did we pick for Avatar Nova in Game Dawn?";
    let c = g.with(QWEN, false, ask).await;
    g.t.done(&c).await;
    let payload = sent(&g.t, "strata")["messages"].to_string();
    assert!(payload.contains("wears indigo") && !payload.contains("uses amber") && !payload.contains("secret phrase"), "{payload}");
    g.t.call("change_chat", json!({"id":a,"archived":true})).await;
    let d = g.with(QWEN, false, ask).await;
    assert_eq!(g.t.done(&d).await["found"], json!([]));
}
