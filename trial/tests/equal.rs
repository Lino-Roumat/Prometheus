//! Conversations of a project are equal: any of them starts threads, asks another one for something and tells the
//! others, and none of that goes on without an end.

mod common;
use common::game::*;
use common::*;
use serde_json::{json, Value};
use std::time::Duration;

/// A conversation of the person's own, with this name.
async fn named(g: &Game, title: &str, words: &str) -> String {
    let chat = g.with(QWEN, false, words).await;
    g.t.done(&chat).await;
    g.t.call("change_chat", json!({ "id": chat, "title": title })).await;
    chat
}

fn tell(message: &str, names: &[&str]) -> String {
    format!("tell_conversations {}", json!({ "message": message, "names": names }))
}

/// Everything the models of this app read in questions with these words.
fn read(g: &Game, words: &str) -> Vec<String> {
    g.t.world.state.questions("strata").iter().map(|q| q["messages"].to_string()).filter(|q| q.contains(words)).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn one_conversation_asks_another_and_the_answer_comes_back() {
    let g = Game::new().await;
    let hero = named(&g, "Hero looks", "Write this: The hero has a red scarf.").await;
    let map = named(&g, "The map", "Write this: An island.").await;
    // it is there already, so nobody is asked
    g.t.ask(Some(&map), QWEN, &give(&[("hero looks", "Which colour is the scarf? Write this: Red.")])).await;
    let all = g.answered(&map, 3).await;
    assert_eq!((&all[4]["writtenBy"], &all[4]["brings"][0]["name"]), (&json!("results"), &json!("Hero looks")));
    assert!(all[5]["body"].as_str().unwrap().contains("Red."), "{}", all[5]);

    let c = g.t.chat(&hero).await;
    let job = &c["messages"][2];
    assert_eq!((c["messages"].as_array().unwrap().len(), &job["writtenBy"], &job["givenBy"]), (4, &json!("job"), &json!(map)));
    // it stays a conversation of the person's own, and hears that somebody asks it
    assert_eq!((&c["chat"]["parent"], &c["chat"]["worksFor"], &c["chat"]["title"]), (&Value::Null, &Value::Null, &json!("Hero looks")));
    let asked = read(&g, "Which colour is the scarf? Write this: Red.");
    assert!(asked.iter().any(|q| q.contains("Another conversation of this project asks this one") && q.contains("The hero has a red scarf.")), "{asked:?}");
    assert!(asked.iter().all(|q| !q.contains("This chat is a thread")), "{asked:?}");
    // a small model would take the name for a thing, so the question says what it is
    let read_first = read(&g, "hero looks");
    assert!(read_first.iter().any(|q| q.contains("is another conversation of this project. Only to have work done")), "{read_first:?}");

    // and the other way round, now that nobody waits any more
    g.t.ask(Some(&hero), QWEN, &give(&[("The map", "How big is it? Write this: Small.")])).await;
    let all = g.answered(&hero, 4).await;
    assert_eq!(all[6]["brings"][0]["thread"], json!(map));
    assert_eq!(g.chats().await.len(), 2, "no thread was started for any of it");
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_is_given_to_a_conversation_that_waits_for_this_one() {
    let g = Game::new().await;
    let hero = named(&g, "Hero looks", "Hello").await;
    let map = named(&g, "The map", "Hello").await;
    g.t.ask(Some(&map), QWEN, &give(&[("Hero looks", "Look slowly")])).await;
    g.t.done(&map).await;
    g.t.until(&hero, |m, _| m["body"].as_str().unwrap().contains("word2")).await;
    g.t.call("stop", json!({ "id": hero })).await;
    g.t.done(&hero).await;
    assert_eq!(g.thread("Hero looks").await["worksFor"], json!(map));

    // the person goes on there, and it tries to hand something back to the one that waits
    g.t.ask(Some(&hero), QWEN, &give(&[("The map", "Do it yourself")])).await;
    let m = g.t.done(&hero).await;
    assert_eq!(m["steps"][0]["state"], "failed", "{m}");
    assert!(m["body"].as_str().unwrap().contains("Nothing was given to \"The map\", because it waits for what this chat finds."), "{m}");
    // what the person was told there is what comes back
    let all = g.answered(&map, 3).await;
    assert_eq!(all[4]["brings"][0]["thread"], json!(hero));
    assert_eq!(g.chats().await.len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_conversation_on_a_job_goes_to_no_other() {
    let g = Game::new().await;
    let hero = named(&g, "Hero looks", "Hello").await;
    let map = named(&g, "The map", "Hello").await;
    named(&g, "Music", "Hello").await;
    // told in so many words to use threads, it can start them, and one with a name that is there is a new one
    g.t.ask(Some(&map), QWEN, &give(&[("Hero looks", &give(&[("Music", "Write this: Drums.")]))])).await;
    g.answer(&hero, json!({ "yes": true })).await;
    let all = g.answered(&map, 3).await;
    assert!(all[5]["body"].as_str().unwrap().contains("Drums."), "{}", all[5]);
    let music: Vec<Value> = g.chats().await.into_iter().filter(|c| c["title"] == "Music").collect();
    assert_eq!((music.len(), music.iter().filter(|c| c["parent"] == json!(hero)).count()), (2, 1));
    // nor does it tell others: its answer goes back, and that is enough
    let job = g.t.world.state.questions("strata").into_iter().find(|q| q["messages"].as_array().unwrap().last().unwrap().to_string().contains("asks this one for the following")).unwrap();
    assert!(!job["tools"].to_string().contains("tell_conversations"), "{}", job["tools"]);
}

/// Each tells the other while both write, and each would answer that with another message.
#[tokio::test(flavor = "multi_thread")]
async fn two_that_tell_each_other_things_come_to_an_end() {
    let g = Game::new().await;
    g.t.connect_online().await;
    const FREE: &str = "openrouter::google/gemma-4-31b:free";
    let (one, two) = (g.with(FREE, false, "Hello").await, g.with(FREE, false, "Hi").await);
    for (chat, title) in [(&one, "One"), (&two, "Two")] {
        g.t.done(chat).await;
        g.t.call("change_chat", json!({ "id": chat, "title": title })).await;
    }
    let on_and_on = |to: &str| format!("leisurely Use: {}", (1..=6).map(|n| tell(&format!("Message {n} for {to}"), &[to])).collect::<Vec<_>>().join(" then "));
    g.t.ask(Some(&one), FREE, &on_and_on("Two")).await;
    g.t.ask(Some(&two), FREE, &on_and_on("One")).await;
    let (a, b) = (g.t.done(&one).await, g.t.done(&two).await);
    let states = |m: &Value| m["steps"].as_array().unwrap().iter().map(|s| s["state"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    // whoever heard something on the way was stopped at the next one it wanted to pass on
    let told: usize = [&a, &b].iter().map(|m| states(m).iter().filter(|s| *s == "done").count()).sum();
    assert!(told < 12 && [&a, &b].iter().any(|m| states(m).contains(&"failed".to_string())), "{:?} {:?}", states(&a), states(&b));
    // a quiet conversation doesn't begin by itself because it was told something
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!((g.t.chat(&one).await["running"].clone(), g.t.chat(&two).await["running"].clone()), (Value::Null, Value::Null));
}
