//! When Prometheus asks before a model creates, deletes or writes to conversations: the person's choice in Settings.

mod common;
use common::game::*;
use common::inside::{Inside, FREE};
use common::*;
use serde_json::{json, Value};

async fn choose(t: &Trial, choice: &str) {
    t.call("set", json!({ "key": "askFirst", "value": choice })).await;
}

/// Lets the model use a tool in this chat of the project. Returns the chat, and what was asked when it asked. Then the
/// answer is yes.
async fn does(g: &Game, main: bool, words: &str) -> (String, Option<Value>) {
    let chat = g.with(QWEN, main, words).await;
    let m = g.t.until(&chat, |m, running| asking(m).is_some() || !running).await;
    let asked = asking(&m).map(|s| s["shown"].clone());
    if let Some(step) = asking(&m) {
        g.t.call("reply", json!({ "id": step["id"], "yes": true })).await;
        g.t.until(&chat, |m, _| asking(m).is_none()).await;
    }
    (chat, asked)
}

fn what(asked: &Option<Value>) -> &str {
    asked.as_ref().map_or("nothing", |s| s["ask"]["what"].as_str().unwrap())
}

async fn quiet(g: &Game, title: &str) -> String {
    let chat = g.with(QWEN, false, "Write this: Hello.").await;
    g.t.done(&chat).await;
    g.t.call("change_chat", json!({ "id": chat, "title": title })).await;
    chat
}

#[tokio::test(flavor = "multi_thread")]
async fn each_choice_asks_for_what_it_says() {
    // None is a Prometheus where nobody chose yet
    for (choice, creates, deletes, messages) in [(None, true, true, false), (Some("never"), false, false, false), (Some("create_and_delete"), true, true, false), (Some("always"), true, true, true)] {
        let g = Game::new().await;
        if let Some(choice) = choice {
            choose(&g.t, choice).await;
        }
        let or = |asks: bool, card: &'static str| if asks { card } else { "nothing" };
        let old = quiet(&g, "Hero looks").await;

        // a new thread
        let (main, asked) = does(&g, true, &give(&[("Act one", "Write this: She leaves.")])).await;
        assert_eq!(what(&asked), or(creates, "threads"), "{choice:?} new thread");
        g.answered(&main, 2).await;
        let act = g.id("Act one").await;

        // the same one gets more to do
        let (_, asked) = does(&g, true, &give(&[("Act one", "Write this: She takes a boat.")])).await;
        assert_eq!(what(&asked), or(messages, "threads"), "{choice:?} more for a thread");
        g.answered(&main, 4).await;
        assert_eq!(g.t.chat(&act).await["messages"].as_array().unwrap().len(), 4);

        // one is told something
        let (_, asked) = does(&g, true, &format!("Use: tell_conversations {}", json!({ "message": "She is green now.", "names": ["Hero looks"] }))).await;
        assert_eq!(what(&asked), or(messages, "tell"), "{choice:?} telling");
        if let Some(shown) = asked {
            assert_eq!((&shown["message"], &shown["ask"]["names"]), (&json!("She is green now."), &json!(["Hero looks"])));
        }
        assert_eq!(g.t.done(&main).await["steps"][0]["state"], "done");
        g.t.ask(Some(&old), QWEN, "Write this: Paint.").await;
        g.t.done(&old).await;
        assert_eq!(g.t.chat(&old).await["messages"][2]["told"][0]["words"], "She is green now.");

        // a new chat
        let (_, asked) = does(&g, false, r#"Use: add_to_prometheus {"what":"conversation","name":"Tulips","text":"Write this: In October."}"#).await;
        assert_eq!(what(&asked), or(creates, "new_chat"), "{choice:?} new chat");
        let tulips = g.id("Tulips").await;
        assert!(g.t.done(&tulips).await["body"].as_str().unwrap().contains("In October."));

        // archiving and deleting
        let remove = |name: &str, how: &str| format!("Use: remove_from_prometheus {}", json!({ "what": "conversation", "names": [name], "how": how }));
        let (chat, asked) = does(&g, false, &remove("Hero looks", "archive")).await;
        assert_eq!(what(&asked), or(deletes, "remove"), "{choice:?} archiving");
        g.t.done(&chat).await;
        assert_eq!(g.t.chat(&old).await["chat"]["archived"], true);
        let (chat, asked) = does(&g, false, &remove("Tulips", "delete")).await;
        assert_eq!(what(&asked), or(deletes, "remove"), "{choice:?} deleting");
        g.t.done(&chat).await;
        assert_eq!(g.t.code("chat", json!({ "id": tulips })).await, "not_found");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_no_leaves_everything_as_it_was() {
    let g = Game::new().await;
    choose(&g.t, "always").await;
    let old = quiet(&g, "Hero looks").await;
    let no = async |main: bool, words: &str| {
        let chat = g.with(QWEN, main, words).await;
        g.answer(&chat, json!({ "yes": false })).await;
        g.t.done(&chat).await["steps"][0].clone()
    };
    let step = no(true, &format!("Use: tell_conversations {}", json!({ "message": "She is green now." }))).await;
    assert_eq!((&step["state"], &step["shown"]["message"]), (&json!("refused"), &json!("She is green now.")));
    let step = no(false, r#"Use: add_to_prometheus {"what":"conversation","name":"Tulips","text":"Hello"}"#).await;
    assert_eq!(step["state"], "refused");
    assert!(!g.chats().await.iter().any(|c| c["title"] == "Tulips"));
    g.t.ask(Some(&old), QWEN, "Write this: Paint.").await;
    g.t.done(&old).await;
    assert_eq!(g.t.chat(&old).await["messages"][2]["told"], json!([]));
}

/// Nobody looks over a list then, so nothing goes by a name that only comes close.
#[tokio::test(flavor = "multi_thread")]
async fn without_a_question_only_exact_names_go() {
    let i = Inside::new().await;
    choose(&i.0, "never").await;
    for title in ["Printer does not print", "Old printer trouble", "Boat trip"] {
        let id = i.talked("hello").await;
        i.0.call("change_chat", json!({ "id": id, "title": title })).await;
    }
    for name in ["printers", "printer", "Boat"] {
        let (chat, step) = i.does("remove_from_prometheus", json!({ "what": "conversation", "names": [name], "how": "delete" })).await;
        assert_eq!(step["state"], "failed", "{name}");
        assert!(i.found(&chat).await.contains("Nothing was done yet."));
    }
    let count = async || i.0.call("chats", json!({})).await.as_array().unwrap().iter().filter(|c| ["Printer does not print", "Old printer trouble", "Boat trip"].contains(&c["title"].as_str().unwrap())).count();
    assert_eq!(count().await, 3);
    let (_, step) = i.does("remove_from_prometheus", json!({ "what": "conversation", "names": ["boat trip", "Old printer trouble"], "how": "delete" })).await;
    assert_eq!((&step["state"], count().await), (&json!("done"), 1));
}

#[tokio::test(flavor = "multi_thread")]
async fn other_questions_stay_with_never() {
    let i = Inside::new().await;
    i.0.connect_online().await;
    choose(&i.0, "never").await;
    let (chat, step) = i.asks("add_to_prometheus", json!({ "what": "conversation", "text": "Hello", "model": "gemma-4-31b" })).await;
    assert_eq!(step["shown"]["ask"]["what"], "to_cloud");
    i.reply(&chat, &step, json!({ "yes": false })).await;
    i.project("Boat").await;
    let (chat, step) = i.asks("remove_from_prometheus", json!({ "what": "project", "names": ["Boat"], "how": "delete" })).await;
    assert_eq!(step["shown"]["ask"]["what"], "remove");
    i.reply(&chat, &step, json!({ "yes": false })).await;
    assert_eq!(i.projects().await.len(), 1);

    // one question is enough for a new chat online, also when new ones need a yes
    choose(&i.0, "always").await;
    let (chat, step) = i.asks("add_to_prometheus", json!({ "what": "conversation", "name": "Online", "text": "Hello", "model": "gemma-4-31b" })).await;
    assert_eq!((&step["shown"]["ask"]["what"], &step["shown"]["text"]), (&json!("to_cloud"), &json!("Hello")));
    assert_eq!(i.reply(&chat, &step, json!({ "yes": true })).await["state"], "done");
    let (chat, step) = i.asks_as(FREE, "add_to_prometheus", json!({ "what": "conversation", "text": "Hello" })).await;
    assert_eq!(step["shown"]["ask"]["what"], "new_chat");
    i.reply(&chat, &step, json!({ "yes": false })).await;
}

/// A web page could tell a model to stop asking.
#[tokio::test(flavor = "multi_thread")]
async fn a_model_can_ask_more_by_itself_but_not_less() {
    let i = Inside::new().await;
    let set = |to: &str| json!({ "what": "setting", "name": "ask_before_changing_conversations", "to": to });
    let now = async || i.start().await["settings"]["askFirst"].clone();
    let (_, step) = i.does("change_in_prometheus", set("always")).await;
    assert_eq!((&step["state"], now().await), (&json!("done"), json!("always")));
    for to in ["create_and_delete", "never"] {
        let (chat, step) = i.asks("change_in_prometheus", set(to)).await;
        assert_eq!((&step["shown"]["ask"]["what"], now().await), (&json!("ask_less"), json!("always")));
        i.reply(&chat, &step, json!({ "yes": false })).await;
        assert_eq!(now().await, "always");
    }
    let (chat, step) = i.asks("change_in_prometheus", set("never")).await;
    i.reply(&chat, &step, json!({ "yes": true })).await;
    assert_eq!(now().await, "never");
}

/// Results come back by themselves, so threads and their chat could keep each other going.
#[tokio::test(flavor = "multi_thread")]
async fn after_many_jobs_without_a_word_from_the_person_it_asks_again() {
    let g = Game::new().await;
    choose(&g.t, "never").await;
    let names: Vec<String> = (1..=32).map(|n| format!("Chapter {n}")).collect();
    let lists: Vec<String> = names.chunks(8).map(|c| give(&c.iter().map(|n| (n.as_str(), "Write this: Words.")).collect::<Vec<_>>())).collect();
    let main = g.main(&lists.join(" then ").replace("then Use: ", "then ")).await;
    let m = g.t.until(&main, |m, _| asking(m).is_some()).await;
    let steps = m["steps"].as_array().unwrap();
    assert_eq!(steps.iter().filter(|s| s["state"] == "done").count(), 3, "24 began without a question: {m}");
    assert_eq!(asking(&m).unwrap()["shown"]["threads"].as_array().unwrap().len(), 8);
    g.answer(&main, json!({ "yes": false })).await;
    g.t.call("stop_threads", json!({ "id": main })).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_busy_thread_is_no_way_around_the_question() {
    let g = Game::new().await;
    let main = g.share(&[("Act one", "slowly"), ("Act two", "slowly")], json!({ "yes": true })).await;
    g.t.done(&main).await;
    g.t.until(&g.id("Act one").await, |m, _| m["body"].as_str().unwrap().contains("word2")).await;
    // the second still waits for its turn and can't take more now, so this would be a new one
    let (_, asked) = does(&g, true, &give(&[("Act two", "Write this: More.")])).await;
    assert_eq!(what(&asked), "threads");
    // the model is only told that a list comes first where that is so
    let told = |g: &Game| g.t.world.state.questions("strata").last().unwrap().to_string();
    assert!(told(&g).contains("The person sees the list first"));
    g.t.call("stop_threads", json!({ "id": main })).await;
    choose(&g.t, "never").await;
    let other = Game::new().await;
    choose(&other.t, "never").await;
    let chat = other.main("Hello").await;
    other.t.done(&chat).await;
    let said = told(&other);
    assert!(said.contains("They begin at once.") && said.contains("all in one call: they begin at once.") && !said.contains("sees the list first") && !said.contains("{then}"), "{said}");
}
