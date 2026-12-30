//! Conversations that coordinate: threads ask the one that started them, it decides or asks the person, and one tells others.

mod common;
use common::game::*;
use common::*;
use prometheus_core::events::Event;
use serde_json::{json, Value};
use std::time::Duration;

const FREE: &str = "openrouter::google/gemma-4-31b:free";

/// A job that asks for something first. What stands behind "Write this:" is what the chat above decides.
fn wonders(question: &str) -> String {
    format!("Use: ask_coordinator {}", json!({ "question": question }))
}

fn by(messages: &[Value]) -> Vec<&str> {
    messages.iter().filter(|m| m["role"] == "user").map(|m| m["writtenBy"].as_str().unwrap_or("person")).collect()
}

/// What the model read last in a request of this app that holds these words.
fn read(t: &Trial, app: &str, words: &str) -> Vec<String> {
    t.world.state.questions(app).iter().map(|q| q["messages"].to_string()).filter(|q| q.contains(words)).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_thread_asks_and_goes_on_with_the_decision() {
    let g = Game::new().await;
    let first = wonders("What is the hero called? Write this: Her name is Kai.");
    let main = g.say(&give(&[("Act one", &first), ("Act two", "Write this: She comes home.")])).await;
    // a name from the person stays, so it doesn't matter when the model finds a better one
    g.t.call("change_chat", json!({ "id": main, "title": "The plot" })).await;
    g.answer(&main, json!({ "yes": true })).await;
    let all = g.answered(&main, 3).await;
    assert_eq!(by(&all), ["person", "questions", "results"]);
    assert!(all[2]["body"].as_str().unwrap().starts_with("Act one: What is the hero called?"), "{}", all[2]);
    assert!(all[3]["body"].as_str().unwrap().starts_with("Her name is Kai."));
    // both results come together, once the decision has done its work
    let brings = all[4]["brings"].as_array().unwrap();
    assert!(brings.len() == 2 && brings.iter().all(|b| b["answer"].is_string()));
    assert!(all[5]["body"].as_str().unwrap().contains("Her name is Kai."));

    let one = g.t.chat(&g.id("Act one").await).await;
    let messages = one["messages"].as_array().unwrap();
    assert_eq!((by(messages), &one["chat"]["asks"]), (vec!["job", "reply"], &json!(false)));
    assert_eq!((&messages[2]["brings"][0]["name"], &messages[2]["brings"][0]["answer"]), (&json!("The plot"), &all[3]["id"]));
    // the one beside it heard before it began, so it won't ask the same
    let two = g.t.chat(&g.id("Act two").await).await;
    let told = two["messages"][0]["told"].as_array().unwrap();
    assert!(told.len() == 1 && told[0]["words"].as_str().unwrap().contains("Her name is Kai."), "{two}");
    assert!(read(&g.t, "strata", "told this one, newest last").iter().any(|q| q.contains("She comes home.")));
    // it only decides there: nothing is started, changed or passed on
    let asked = g.t.world.state.questions("strata").into_iter().find(|q| q["messages"].to_string().contains("need a decision")).unwrap();
    let tools: Vec<&str> = asked["tools"].as_array().unwrap().iter().map(|t| t["function"]["name"].as_str().unwrap()).collect();
    assert!(tools.contains(&"ask_person") && !tools.contains(&"start_threads") && !tools.contains(&"tell_conversations") && !tools.contains(&"add_to_prometheus"), "{tools:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_person_decides_when_only_they_can() {
    let g = Game::new().await;
    let card = json!({ "questions": [{ "question": "What is she called?", "choices": ["Kai", "Ada"] }] });
    // these are words for the pretend models that hand it on as well
    let jobs = [("Act one", wonders(&format!("Use: ask_person {card} when told nothing")).replace(" when ", " \\u0077hen ")), ("Act two", "Write this: She comes home.".into())];
    let main = g.share(&jobs.each_ref().map(|(n, j)| (*n, j.as_str())), json!({ "yes": true })).await;
    let m = g.t.until(&main, |m, _| asking(m).is_some_and(|s| s["tool"] == "ask_person")).await;
    // the others go on meanwhile, and nothing comes back too early
    assert_eq!(g.t.done(&g.id("Act two").await).await["body"], "She comes home.");
    assert_eq!(g.thread("Act one").await["asks"], true);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(g.t.chat(&main).await["messages"].as_array().unwrap().len(), 4);
    g.t.call("answer_card", json!({ "id": asking(&m).unwrap()["id"], "at": 0, "given": { "picked": [0] }, "model": QWEN, "effort": "off" })).await;
    let all = g.answered(&main, 4).await;
    assert_eq!(by(&all), ["person", "questions", "answers", "results"]);
    assert!(read(&g.t, "strata", "The answer from the chat that gave you this job").last().unwrap().contains("What is she called? Kai"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_asks_twice_at_most() {
    let g = Game::new().await;
    let one = |n: usize| format!("ask_coordinator {}", json!({ "question": format!("Question {n}? Write this: Yes, {n}.") }));
    let job = format!("Use: {} then {} then {}", one(1), one(2), one(3));
    // "then" is a word for the pretend model that starts it as well
    let main = g.say(&give(&[("Act one", &job)]).replace(" then ", " \\u0074hen ")).await;
    g.answer(&main, json!({ "yes": true })).await;
    let all = g.answered(&main, 4).await;
    assert_eq!(by(&all), ["person", "questions", "questions", "results"]);
    let act = g.t.chat(&g.id("Act one").await).await;
    let last = act["messages"].as_array().unwrap().last().unwrap();
    assert_eq!((by(act["messages"].as_array().unwrap()), &last["steps"][0]["state"]), (vec!["job", "reply", "reply"], &json!("failed")), "{last}");
    // more to do is a new job, and in a chat of their own the person is there to be asked
    let offers = |q: &Value| q["tools"].to_string().contains("ask_coordinator");
    let count = g.t.world.state.questions("strata").iter().filter(|q| offers(q)).count();
    g.with(QWEN, false, "Write this: Well.").await;
    let act = g.id("Act one").await;
    g.t.ask(Some(&act), QWEN, "Write this: Mine.").await;
    g.t.done(&act).await;
    assert_eq!(g.t.world.state.questions("strata").iter().filter(|q| offers(q)).count(), count);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_decision_that_failed_waits_for_the_person() {
    let g = Game::new().await;
    let main = g.share(&[("Act one", &wonders("Shall it break?"))], json!({ "yes": true })).await;
    let all = g.answered(&main, 2).await;
    assert_eq!((by(&all), &all[3]["state"]), (vec!["person", "questions"], &json!("failed")));
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!((g.answered(&main, 2).await.len(), g.thread("Act one").await["asks"].clone()), (4, json!(true)), "it is not tried again and again");
    // in other words it works, but the question is a thread's, so the person goes on with the threads instead
    g.say("Write this: Never mind.").await;
    let all = g.answered(&main, 4).await;
    assert_eq!(by(&all), ["person", "questions", "person", "questions"], "after the person said something it is tried once more");
    g.t.call("stop_threads", json!({ "id": main })).await;
    let act = g.id("Act one").await;
    g.t.ask(Some(&act), QWEN, "Write this: It does not.").await;
    let all = g.answered(&main, 5).await;
    assert!(all[9]["body"].as_str().unwrap().contains("It does not."), "the person can also decide in the thread");
}

#[tokio::test(flavor = "multi_thread")]
async fn stopping_all_also_stops_what_is_decided_for_them() {
    let g = Game::new().await;
    let main = g.share(&[("Act one", &wonders("Think about it slowly"))], json!({ "yes": true })).await;
    g.t.until(&main, |m, _| m["body"].as_str().unwrap().contains("word2")).await;
    g.t.call("stop_threads", json!({ "id": main })).await;
    assert_eq!(g.t.done(&main).await["state"], "stopped");
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(g.t.chat(&g.id("Act one").await).await["messages"].as_array().unwrap().len(), 2);
    g.t.call("resume_threads", json!({ "id": main })).await;
    let all = g.answered(&main, 4).await;
    assert_eq!(by(&all), ["person", "questions", "questions", "results"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_reaches_a_quiet_conversation_with_its_next_question() {
    let g = Game::new().await;
    g.t.connect_online().await;
    let chat = g.with(QWEN, false, "Write this: The hero is red.").await;
    g.t.done(&chat).await;
    g.t.call("change_chat", json!({ "id": chat, "title": "Hero looks" })).await;
    let main = g.say(&format!("Use: tell_conversations {}", json!({ "message": "The hero is green now.", "names": ["hero looks"] }))).await;
    let m = g.t.done(&main).await;
    assert_eq!(m["steps"][0]["shown"], json!({ "message": "The hero is green now.", "names": ["Hero looks"], "count": 1 }));
    assert_eq!(g.t.chat(&chat).await["messages"].as_array().unwrap().len(), 2, "nothing starts by it");

    // a model on this PC said it, so one online doesn't hear it
    g.t.ask(Some(&chat), FREE, "Write this: Online.").await;
    g.t.done(&chat).await;
    assert!(read(&g.t, "online", "green now").is_empty());
    g.t.ask(Some(&chat), QWEN, "Write this: Paint.").await;
    let m = g.t.done(&chat).await;
    let now = read(&g.t, "strata", "told this one, newest last");
    assert!(now.len() == 1 && now[0].contains(": The hero is green now.") && m["body"] == "Paint.", "{now:?}");
    let question = g.t.chat(&chat).await["messages"][4].clone();
    assert_eq!((&question["told"][0]["words"], &question["told"][0]["chatId"]), (&json!("The hero is green now."), &json!(main)));
    // it stays with that question, once
    g.t.ask(Some(&chat), QWEN, "Write this: More.").await;
    g.t.done(&chat).await;
    let after = read(&g.t, "strata", "Write this: More.");
    assert_eq!(after.last().unwrap().matches("The hero is green now.").count(), 1);
    // it can tell others as well
    assert!(g.t.world.state.questions("strata").last().unwrap()["tools"].to_string().contains("tell_conversations"));
    g.t.call("delete_chat", json!({ "id": main })).await;
    assert_eq!(g.t.chat(&chat).await["messages"][4]["told"], json!([]), "what is deleted is not told again");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_is_taken_in_while_a_thread_works() {
    let g = Game::new().await;
    g.t.connect_online().await;
    let main = g.with(FREE, true, &give(&[("Act one", "slowly")])).await;
    g.answer(&main, json!({ "yes": true })).await;
    let act = g.id("Act one").await;
    g.t.until(&act, |m, _| m["body"].as_str().unwrap().contains("word2")).await;
    g.with(FREE, true, &format!("Use: tell_conversations {}", json!({ "message": "The hero is green now." }))).await;
    let m = g.t.until(&main, |m, _| m["steps"][0]["tool"] == "tell_conversations" && m["state"] == "done").await;
    assert!(m["body"].as_str().unwrap().contains("under way: \"Act one\""), "{m}");
    let m = g.t.done(&act).await;
    assert_eq!(m["body"].as_str().unwrap().matches("word60").count(), 2, "it looked at its work again");
    let heard = |e: &Event| matches!(e, Event::Phase { chat_id, from, .. } if *chat_id == act && *from == [main.clone()]);
    assert_eq!(g.t.events.lock().unwrap().iter().filter(|e| heard(e)).count(), 1, "the screen says whose words it reads");
    assert_eq!(g.t.chat(&act).await["messages"][0]["told"][0]["words"], "The hero is green now.");
    assert!(read(&g.t, "online", "While you worked, another conversation").len() == 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_chat_hears_what_is_new_in_its_threads() {
    let g = Game::new().await;
    let main = g.share(&[("Act one", "Write this: Hello.")], json!({ "yes": true })).await;
    g.answered(&main, 2).await;
    let other = g.with(QWEN, false, "Is the sea calm?").await;
    g.t.done(&other).await;
    let chat = g.id("Act one").await;
    g.t.ask(Some(&chat), QWEN, "Shall we paint the boat?").await;
    g.t.done(&chat).await;
    g.say("Write this: One.").await;
    g.t.done(&main).await;
    let first = read(&g.t, "strata", "Write this: One.").pop().unwrap();
    assert!(first.contains("(done, new there: \\\"Shall we paint the boat?\\\")") && !first.contains("Is the sea calm?"), "{first}");
    g.say("Write this: Two.").await;
    g.t.done(&main).await;
    let second = read(&g.t, "strata", "Write this: Two.").pop().unwrap();
    assert!(!second.contains("new there") && second.contains("(done)"), "it is told once: {second}");
}
