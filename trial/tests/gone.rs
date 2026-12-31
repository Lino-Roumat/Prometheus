//! Answers that a newer one takes the place of, and messages the person deletes.

mod common;
use common::game::*;
use common::*;
use serde_json::{json, Value};

async fn again(t: &Trial, id: &Value, words: Option<&str>) {
    t.call("again", json!({ "messageId": id, "text": words, "model": GEMMA, "effort": "off" })).await;
}

async fn bodies(t: &Trial, chat: &str) -> Vec<String> {
    t.chat(chat).await["messages"].as_array().unwrap().iter().map(|m| m["body"].as_str().unwrap().into()).collect()
}

async fn stop(t: &Trial, chat: &str) -> Value {
    t.until(chat, |m, _| m["body"].as_str().unwrap().contains("word3")).await;
    t.call("stop", json!({ "id": chat })).await;
    t.done(chat).await
}

#[tokio::test]
async fn only_the_newest_answer_is_kept() {
    let t = Trial::new(&["ollama"]).await;
    let notes = t.call("add_file", json!({ "name": "notes.txt", "mime": "text/plain", "size": 3, "text": "Ada" })).await;
    let id = t.call("ask", json!({ "text": "about lighthouses", "files": [notes["id"]], "model": GEMMA, "effort": "off" })).await["chat"]["id"].as_str().unwrap().to_string();
    let one = t.done(&id).await;
    again(&t, &one["id"], None).await;
    let two = t.done(&id).await;
    assert_ne!(one["id"], two["id"]);
    assert_eq!((&two["earlier"], t.code("branch", json!({ "id": one["id"] })).await.as_str()), (&Value::Null, "not_found"));

    t.ask(Some(&id), GEMMA, "And after that").await;
    t.done(&id).await;
    let question = t.chat(&id).await["messages"][0]["id"].clone();
    again(&t, &question, Some("about windmills")).await;
    t.done(&id).await;
    let now = bodies(&t, &id).await;
    assert!(now.len() == 2 && now[0] == "about windmills" && now[1].ends_with("about windmills"), "{now:?}");
    assert_eq!(t.chat(&id).await["messages"][0]["files"][0]["name"], "notes.txt", "its file came along");
    for old in [&question, &two["id"]] {
        assert_eq!(t.code("branch", json!({ "id": old })).await, "not_found");
    }
    // the chat goes by its first name still
    t.call("change_chat", json!({ "id": id, "title": "Buildings" })).await;
    for words in ["lighthouses", "after that"] {
        assert_eq!(t.call("search", json!({ "text": words })).await, json!([]));
    }
}

#[tokio::test]
async fn the_answer_before_comes_back_when_the_new_one_was_not_finished() {
    let t = Trial::new(&["ollama"]).await;
    let id = t.ask(None, GEMMA, "first").await;
    let one = t.done(&id).await;
    t.ask(Some(&id), GEMMA, "second").await;
    t.done(&id).await;
    let before = bodies(&t, &id).await;

    // a question in other words, stopped before its answer was there
    let question = t.chat(&id).await["messages"][0]["id"].clone();
    again(&t, &question, Some("write slowly")).await;
    assert_eq!(t.code("bring_back", json!({ "id": one["id"] })).await, "still_answering");
    let cut = stop(&t, &id).await;
    assert_eq!(cut["earlier"], question);
    // the same once more, which is a second answer to the new question
    again(&t, &cut["id"], None).await;
    let cut = stop(&t, &id).await;
    let v = t.call("bring_back", json!({ "id": cut["id"] })).await;
    // A second stop must still let the person get the complete conversation back.
    assert_eq!(v["messages"][0]["id"], question);
    assert_eq!(bodies(&t, &id).await, before);

    // and the whole conversation that was there
    let id = t.ask(None, GEMMA, "first").await;
    t.done(&id).await;
    t.ask(Some(&id), GEMMA, "second").await;
    t.done(&id).await;
    again(&t, &t.chat(&id).await["messages"][0]["id"].clone(), Some("write slowly")).await;
    let cut = stop(&t, &id).await;
    t.call("bring_back", json!({ "id": cut["id"] })).await;
    assert_eq!(bodies(&t, &id).await, before);
    assert_eq!(t.code("branch", json!({ "id": cut["id"] })).await, "not_found");
    assert_eq!(t.code("bring_back", json!({ "id": t.done(&id).await["id"] })).await, "bad_request");
}

#[tokio::test]
async fn a_question_goes_with_everything_after_it() {
    let t = Trial::new(&["ollama"]).await;
    let id = t.ask(None, GEMMA, "one").await;
    t.done(&id).await;
    for words in ["about windmills", "three lighthouses"] {
        t.ask(Some(&id), GEMMA, words).await;
        t.done(&id).await;
    }
    let all = t.chat(&id).await["messages"].clone();
    assert_eq!(t.code("delete_message", json!({ "id": all[1]["id"] })).await, "bad_request", "an answer is no question");
    let v = t.call("delete_message", json!({ "id": all[2]["id"] })).await;
    assert_eq!((v["messages"].as_array().unwrap().len(), &v["messages"][1]), (2, &all[1]));
    assert_eq!(t.call("search", json!({ "text": "lighthouses" })).await, json!([]));

    // the model doesn't know of it any more either
    t.ask(Some(&id), GEMMA, "write slowly").await;
    assert_eq!(t.code("delete_message", json!({ "id": all[0]["id"] })).await, "still_answering");
    stop(&t, &id).await;
    let asked = t.world.state.questions("ollama");
    assert!(!asked.last().unwrap()["messages"].to_string().contains("windmills"));

    // nothing is left after the first one, so the chat goes
    assert_eq!(t.call("delete_message", json!({ "id": all[0]["id"] })).await, Value::Null);
    assert_eq!((t.code("chat", json!({ "id": id })).await.as_str(), t.call("chats", json!({})).await), ("not_found", json!([])));
}

#[tokio::test(flavor = "multi_thread")]
async fn threads_of_a_deleted_question_stop_and_stay() {
    let g = Game::new().await;
    let main = g.say("Hello").await;
    g.t.done(&main).await;
    g.share(&[("Act one", "write slowly")], json!({ "yes": true })).await;
    let thread = g.id("Act one").await;
    g.t.done(&main).await;
    g.t.until(&thread, |m, _| m["body"].as_str().unwrap().contains("word3")).await;
    let question = g.t.chat(&main).await["messages"][2]["id"].clone();
    let v = g.t.call("delete_message", json!({ "id": question })).await;
    assert_eq!((v["messages"].as_array().unwrap().len(), &v["chat"]["waits"]), (2, &json!(false)));
    assert_eq!(g.t.done(&thread).await["state"], "stopped");
    let job = g.t.chat(&thread).await["messages"][0]["id"].clone();
    assert_eq!(g.t.code("delete_message", json!({ "id": job })).await, "bad_request", "another chat wrote that");

    // finishing it brings nothing to the chat that gave it, which knows nothing of it
    g.t.call("again", json!({ "messageId": g.t.done(&thread).await["id"], "model": QWEN, "effort": "off" })).await;
    assert_eq!(g.t.done(&thread).await["state"], "done");
    g.say("Anything new?").await;
    assert_eq!(g.answered(&main, 2).await[2]["brings"], json!([]));
}

#[tokio::test(flavor = "multi_thread")]
async fn what_a_deleted_question_brought_comes_again() {
    let g = Game::new().await;
    // the second one waits for a yes that never comes
    let jobs = [("Act one", "Write this: The hero leaves home."), ("Act two", &give(&[("Act three", "x")]))];
    let main = g.share(&jobs, json!({ "yes": true })).await;
    g.t.done(&main).await;
    let (one, two) = (g.id("Act one").await, g.id("Act two").await);
    g.t.done(&one).await;
    g.t.until(&two, |m, _| asking(m).is_some()).await;
    g.say("How far are you?").await;
    let all = g.answered(&main, 2).await;
    assert_eq!(all[2]["brings"][0]["thread"], json!(one));
    g.t.call("delete_message", json!({ "id": all[2]["id"] })).await;
    g.t.call("stop", json!({ "id": two })).await;
    g.t.done(&two).await;

    // meanwhile the thread wrote a better result, which is the one that counts
    let last = g.t.done(&one).await;
    g.say("And now?").await;
    let all = g.answered(&main, 2).await;
    assert_eq!(all[2]["brings"][0]["answer"], last["id"]);
    g.t.call("again", json!({ "messageId": last["id"], "model": QWEN, "effort": "off" })).await;
    g.t.done(&one).await;
    g.say("Once more").await;
    let all = g.answered(&main, 3).await;
    let read = g.t.world.state.questions("strata").iter().rfind(|q| q["messages"].to_string().contains("Once more")).unwrap()["messages"].to_string();
    assert!(!read.contains("This thread was deleted") && read.contains("The hero leaves home."), "{read}");
    assert_eq!(all[4]["brings"], json!([]));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_thread_that_changed_files_goes_on_and_keeps_its_way_back() {
    let g = Game::new().await;
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("story.txt"), "Once").unwrap();
    let job = format!("Use: run {}", json!({ "command": "echo x > one.txt; sleep 9", "why": "waits" }));
    let main = g.say(&give(&[("Act one", &job)])).await;
    g.t.until(&main, |m, _| asking(m).is_some()).await;
    // with a folder, it would first have to get its tools for threads
    g.t.app.set_folder(&g.project, folder.path()).unwrap();
    g.answer(&main, json!({ "yes": true })).await;
    let thread = g.id("Act one").await;
    wait_for("the file", async || folder.path().join("one.txt").exists()).await;
    g.t.call("stop", json!({ "id": thread })).await;
    let cut = g.t.done(&thread).await;
    assert_eq!(cut["changes"]["changes"][0]["path"], "one.txt");
    g.t.call("resume_threads", json!({ "id": main })).await;
    g.t.done(&thread).await;
    let all = g.t.chat(&thread).await["messages"].as_array().unwrap().clone();
    assert_eq!((all.len(), &all[1]["id"], &all[2]["writtenBy"]), (4, &cut["id"], &json!("job")));
    g.t.call("undo_changes", json!({ "id": cut["id"], "edited": "ask" })).await;
    assert!(!folder.path().join("one.txt").exists());
}

#[tokio::test]
async fn an_edit_that_runs_out_of_room_keeps_the_whole_conversation() {
    let t = Trial::new(&["ollama"]).await;
    let id = t.ask(None, GEMMA, "a lighthouse").await;
    t.done(&id).await;
    t.ask(Some(&id), GEMMA, "the keeper").await;
    t.done(&id).await;
    let before = t.chat(&id).await["messages"].clone();
    again(&t, &before[0]["id"], Some("toolong")).await;
    let cut = t.done(&id).await;
    assert_eq!(cut["problem"]["code"], "cut_short");
    assert_eq!(cut["earlier"], before[0]["id"]);
    // Trying the same question again should still offer the last complete exchange.
    again(&t, &cut["id"], None).await;
    let retry = t.done(&id).await;
    assert_eq!(retry["problem"]["code"], "cut_short");
    assert_eq!(retry["earlier"], before[0]["id"]);
    let restored = t.call("bring_back", json!({"id":retry["id"]})).await;
    assert_eq!(restored["messages"], before);
}

#[tokio::test]
async fn stopped_edit_changes_the_decision_until_brought_back() {
    let t = Trial::new(&["ollama", "strata"]).await;
    let p = t.call("save_project", json!({"name":"Colours"})).await;
    let ask = async |words: &str, model: &str| {
        let v = t.call("ask", json!({"projectId":p["id"], "text":words, "model":model,"effort":"off"})).await;
        let id = v["chat"]["id"].as_str().unwrap();
        t.done(id).await;
        id.to_string()
    };
    let id = ask("Character A is teal.", GEMMA).await;
    let question = t.chat(&id).await["messages"][0]["id"].clone();
    again(&t, &question, Some("Character A is coral. write slowly")).await;
    let cut = stop(&t, &id).await;
    for (want, absent) in [("coral", "teal"), ("teal", "coral")] {
        // gemma3 knows no tools
        let looks = ask("What colour is it? Use: search_conversations {\"words\":\"Character\"}", QWEN).await;
        // the name of the conversation can still be the question it began with
        let said = t.chat(&looks).await["messages"][1]["body"].to_string();
        let found = said.split_once("the person: ").unwrap().1;
        assert!(found.contains(want) && !found.contains(absent), "{found}");
        // what it found is said there now, and would be found again
        t.call("delete_chat", json!({"id":looks})).await;
        if want == "coral" {
            t.call("bring_back", json!({"id":cut["id"]})).await;
        }
    }
}
