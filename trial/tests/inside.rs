//! What a model does in Prometheus itself when the person asks for it.

mod common;
use common::game::asking;
use common::inside::*;
use common::*;
use prometheus_core::events::Event;
use serde_json::{json, Value};
use std::time::Duration;

#[tokio::test(flavor = "multi_thread")]
async fn a_setting_changes_at_once_and_can_be_taken_back() {
    let i = Inside::new().await;
    let (chat, step) = i.does("change_in_prometheus", json!({ "what": "setting", "name": "theme", "to": "dark" })).await;
    assert_eq!((&step["state"], &step["shown"]["names"], &step["shown"]["to"]), (&json!("done"), &json!(["theme"]), &json!("dark")));
    assert_eq!(step["shown"]["go"], json!({ "view": "settings", "part": "look" }));
    assert_eq!(i.start().await["settings"]["theme"], "dark");
    assert_eq!(i.found(&chat).await, "theme is dark now.");

    i.undo(&step).await;
    assert_eq!(i.start().await["settings"]["theme"], Value::Null, "it was never chosen before");
    let m = i.0.done(&chat).await;
    assert_eq!((&m["steps"][0]["shown"]["undone"], &m["steps"][0]["shown"]["back"]), (&json!(true), &Value::Null));
    assert_eq!(i.0.code("undo_step", json!({ "id": step["id"] })).await, "bad_request", "only once");
    // the model hears of it with the next question
    i.0.ask(Some(&chat), QWEN, "And now?").await;
    i.0.done(&chat).await;
    assert!(i.0.world.state.questions("strata").iter().any(|q| q["messages"].to_string().contains("The person took this back afterwards")));

    // what the person chose since is worth more
    let (_, step) = i.does("change_in_prometheus", json!({ "what": "setting", "name": "theme", "to": "dark" })).await;
    i.0.call("set", json!({ "key": "theme", "value": "light" })).await;
    assert_eq!(i.0.code("undo_step", json!({ "id": step["id"] })).await, "undo_late");
    assert_eq!(i.start().await["settings"]["theme"], "light");

    let (chat, step) = i.does("change_in_prometheus", json!({ "what": "setting", "name": "theme", "to": "pink" })).await;
    assert_eq!(step["state"], "failed");
    assert!(i.found(&chat).await.contains("theme can be: light, dark, windows."));
    let (chat, step) = i.does("change_in_prometheus", json!({ "what": "setting", "name": "running programs", "to": "on" })).await;
    assert_eq!((&step["state"], &step["shown"]["go"]["part"]), (&json!("failed"), &json!("programs")));
    assert!(i.found(&chat).await.starts_with("Only the person can do this, so nothing was done yet."));
}

#[tokio::test(flavor = "multi_thread")]
async fn only_the_person_can_set_instructions_for_every_chat() {
    let i = Inside::new().await;
    let (_, step) = i.does("change_in_prometheus", json!({ "what": "setting", "name": "instructions", "to": "Be brief." })).await;
    assert_eq!(step["state"], "failed");
    assert_eq!(step["shown"]["go"], json!({ "view": "settings", "part": "instructions" }));
    assert_eq!(i.start().await["settings"]["instructions"], Value::Null);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_conversation_begins_and_is_answered_by_itself() {
    let i = Inside::new().await;
    let (chat, step) = i.asks("add_to_prometheus", json!({ "what": "conversation", "name": "Boat trip", "text": "Write this: Pack light." })).await;
    let step = i.reply(&chat, &step, json!({ "yes": true })).await;
    let id = step["shown"]["go"]["chat"].as_str().unwrap().to_string();
    let m = i.0.done(&id).await;
    assert_eq!(m["body"], "Pack light.");
    let new = i.0.chat(&id).await;
    assert_eq!((&new["chat"]["title"], &new["chat"]["parent"], &new["messages"][0]["writtenBy"]), (&json!("Boat trip"), &Value::Null, &json!("asked")));
    assert!(i.0.done(&chat).await["brings"].as_array().unwrap().is_empty());
    // a conversation that a model began can't go on doing things in the app, until the person writes in it
    let asked = |words: &str| i.0.world.state.questions("strata").into_iter().find(|q| q["messages"].as_array().unwrap().last().unwrap()["content"].as_str().unwrap().starts_with(words)).unwrap();
    assert!(!asked("Write this: Pack light.")["tools"].to_string().contains("_prometheus"));
    i.0.ask(Some(&id), QWEN, "And shoes?").await;
    i.0.done(&id).await;
    assert!(asked("And shoes?")["tools"].to_string().contains("add_to_prometheus"));
    // the person has gone on with it, so it stays
    assert_eq!(i.0.code("undo_step", json!({ "id": step["id"] })).await, "undo_late");

    let (chat, step) = i.asks("add_to_prometheus", json!({ "what": "conversation", "text": "Say something slowly" })).await;
    let step = i.reply(&chat, &step, json!({ "yes": true })).await;
    let id = step["shown"]["go"]["chat"].clone();
    i.undo(&step).await;
    assert_eq!(i.0.code("chat", json!({ "id": id })).await, "not_found");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_is_made_filled_and_changed() {
    let i = Inside::new().await;
    let (_, made) = i.does("add_to_prometheus", json!({ "what": "project", "name": "Garden", "text": "Answer in short lists.", "about": "The new garden" })).await;
    let id = made["shown"]["go"]["project"].clone();
    let p = i.projects().await[0].clone();
    assert_eq!((&p["id"], &p["name"], &p["instructions"], &p["about"]), (&id, &json!("Garden"), &json!("Answer in short lists."), &json!("The new garden")));
    let (chat, twice) = i.does("add_to_prometheus", json!({ "what": "project", "name": "garden" })).await;
    assert_eq!(twice["state"], "failed");
    assert!(i.found(&chat).await.contains("already"));

    // what it answered before becomes a file
    let chat = i.talked("Write this: Plant the tulips in October.").await;
    let use_it = json!({ "what": "file", "name": "Plan", "text": "last answer", "project": "Garden" });
    i.0.ask(Some(&chat), QWEN, &format!("Use: add_to_prometheus {use_it}")).await;
    let file = i.0.done(&chat).await["steps"][0].clone();
    let files = i.projects().await[0]["files"].clone();
    assert_eq!((&files[0]["name"], &file["shown"]["place"]), (&json!("Plan.md"), &json!("Garden")));
    assert_eq!(i.0.call("file_words", json!({ "id": files[0]["id"] })).await, "Plant the tulips in October.");
    assert_eq!(i.0.code("undo_step", json!({ "id": made["id"] })).await, "undo_late", "a project with something in it stays");

    // into the project, and out of it again
    let (_, moved) = i.does("change_in_prometheus", json!({ "what": "conversation", "field": "project", "to": "garden" })).await;
    assert_eq!(moved["shown"]["to"], "Garden");
    let here = moved["shown"]["go"]["chat"].as_str().unwrap().to_string();
    assert_eq!(i.0.chat(&here).await["chat"]["projectId"], id);
    i.undo(&moved).await;
    assert_eq!(i.0.chat(&here).await["chat"]["projectId"], Value::Null);

    let (chat, more) = i.asks("change_in_prometheus", json!({ "what": "project", "name": "Garden", "field": "add_to_instructions", "to": "Use metres." })).await;
    let more = i.reply(&chat, &more, json!({ "yes": true })).await;
    assert_eq!(i.projects().await[0]["instructions"], "Answer in short lists.\nUse metres.");
    i.undo(&more).await;
    assert_eq!(i.projects().await[0]["instructions"], "Answer in short lists.");
    let (_, leaf) = i.does("change_in_prometheus", json!({ "what": "project", "name": "Garden", "field": "icon", "to": "Leaf" })).await;
    assert_eq!((&leaf["state"], &i.projects().await[0]["icon"]), (&json!("done"), &json!("leaf")));

    i.undo(&file).await;
    let (_, step) = i.does("add_to_prometheus", json!({ "what": "project", "name": "Mistake" })).await;
    i.undo(&step).await;
    assert_eq!(i.projects().await.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn what_a_small_model_leaves_out_is_understood() {
    let i = Inside::new().await;
    let (chat, step) = i.does("change_in_prometheus", json!({ "what": "conversation", "name": "this conversation", "to": "Fish" })).await;
    assert_eq!((&step["state"], &step["shown"]["field"], &i.0.chat(&chat).await["chat"]["title"]), (&json!("done"), &json!("name"), &json!("Fish")));
    let (chat, step) = i.does("change_in_prometheus", json!({ "what": "setting", "name": "web_search", "to": "false" })).await;
    assert_eq!((&step["state"], &step["shown"]["what"], &i.0.chat(&chat).await["chat"]["web"]), (&json!("done"), &json!("conversation"), &json!(false)));
    assert_eq!(i.start().await["settings"]["web"], Value::Null, "the other conversations keep it");
    let (chat, _) = i.does("change_in_prometheus", json!({ "what": "conversation", "to": "on" })).await;
    assert!(i.found(&chat).await.starts_with("Nothing was done yet."));
}

/// A conversation is called after what was asked in it, so the request holds the same words as what it is about.
#[tokio::test(flavor = "multi_thread")]
async fn a_word_finds_all_that_are_about_it_and_not_the_request() {
    let i = Inside::new().await;
    for title in ["Printer does not print", "Old printer trouble", "Boat"] {
        let id = i.talked("hello").await;
        i.0.call("change_chat", json!({ "id": id, "title": title })).await;
    }
    let chat = i.0.ask(None, QWEN, r#"Delete chats about printers. Use: remove_from_prometheus {"what":"conversation","names":["printers"],"how":"delete"}"#).await;
    let m = i.0.until(&chat, |m, _| asking(m).is_some()).await;
    let items = asking(&m).unwrap()["shown"]["ask"]["items"].to_string();
    assert!(items.contains("Old printer trouble") && items.contains("Printer does not print") && !items.contains("Delete chats"), "{items}");
    i.reply(&chat, asking(&m).unwrap(), json!({ "yes": false })).await;

    let chat = i.0.ask(None, QWEN, r#"What about my boat? Use: look_in_prometheus {"what":"conversations","words":"boat"}"#).await;
    let said = i.found(&chat).await;
    assert!(said.contains("\"Boat\"") && !said.contains("What about"), "{said}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_goes_with_its_main_conversation() {
    let i = Inside::new().await;
    let project = i.project("Boat").await["id"].clone();
    let main = i.0.call("ask", json!({ "projectId": project, "main": true, "text": "Hello", "model": QWEN, "effort": "off" })).await["chat"]["id"].as_str().unwrap().to_string();
    i.0.done(&main).await;
    let (chat, step) = i.does("remove_from_prometheus", json!({ "what": "conversation", "names": ["Boat"], "how": "archive" })).await;
    assert_eq!(step["state"], "failed");
    assert!(i.found(&chat).await.contains("main conversation of a project"));
    assert_eq!(i.0.code("change_chat", json!({ "id": main, "archived": true })).await, "bad_request");

    let (chat, step) = i.asks("remove_from_prometheus", json!({ "what": "project", "names": ["Boat"], "how": "archive" })).await;
    assert_eq!(step["shown"]["ask"]["items"][0]["about"], json!({ "chats": 1, "files": 0 }));
    i.reply(&chat, &step, json!({ "yes": true })).await;
    assert_eq!(i.projects().await[0]["archived"], true);
    let (_, step) = i.does("remove_from_prometheus", json!({ "what": "project", "names": ["Boat"], "how": "bring_back" })).await;
    assert_eq!((&step["state"], &step["shown"]["go"]["project"]), (&json!("done"), &project));
    assert_eq!(i.projects().await[0]["archived"], false);

    let (chat, step) = i.asks("remove_from_prometheus", json!({ "what": "project", "names": ["Boat"], "how": "delete" })).await;
    i.reply(&chat, &step, json!({ "yes": true })).await;
    assert!(i.projects().await.is_empty());
    assert_eq!(i.0.code("chat", json!({ "id": main })).await, "not_found", "its conversations go too");
    assert_eq!(i.0.chat(&chat).await["messages"][1]["steps"][0]["state"], "done");
}

#[tokio::test(flavor = "multi_thread")]
async fn creations_are_found_by_the_screen() {
    let i = Inside::new().await;
    let made = i.talked("code").await;
    let answer = i.0.done(&made).await["id"].as_str().unwrap().to_string();
    let mark = format!("{answer}/0");
    let all = json!([{ "id": mark, "name": "water.glsl", "kind": "Document", "chatId": made, "at": 1 }]);
    // stands for a screen that is open
    let screen = async |chat: &str| {
        for _ in 0..500 {
            let ask = i.0.events.lock().unwrap().iter().rev().find_map(|e| if let Event::Creations { ask, .. } = e { Some(ask.clone()) } else { None });
            if let Some(ask) = ask {
                i.0.call("creations_found", json!({ "ask": ask, "all": all })).await;
            }
            let m = i.0.chat(chat).await["messages"].as_array().unwrap().last().unwrap().clone();
            if m["state"] == "done" || asking(&m).is_some() {
                return m;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("nothing happened")
    };
    let chat = i.0.ask(None, QWEN, &format!("Use: look_in_prometheus {}", json!({ "what": "creations" }))).await;
    let m = screen(&chat).await;
    assert!(m["body"].as_str().unwrap().contains("- \"water.glsl\" (document, made in"), "{m}");

    let chat = i.0.ask(None, QWEN, &format!("Use: remove_from_prometheus {}", json!({ "what": "creation", "names": ["water.glsl"], "how": "archive" }))).await;
    let m = screen(&chat).await;
    let step = i.reply(&chat, asking(&m).unwrap(), json!({ "yes": true })).await;
    let marks = i.0.call("creations", json!({ "from": 0 })).await["marked"].clone();
    assert_eq!((&marks[0]["id"], &marks[0]["hidden"]), (&json!(mark), &json!(true)));
    i.undo(&step).await;
    assert_eq!(i.0.call("creations", json!({ "from": 0 })).await["marked"], json!([]));
}

#[tokio::test(flavor = "multi_thread")]
async fn models_and_connectors() {
    let i = Inside::new().await;
    i.0.connect_online().await;
    let (chat, _) = i.does("look_in_prometheus", json!({ "what": "connectors" })).await;
    let said = i.found(&chat).await;
    assert!(said.contains("- \"GitHub\" (not connected)") && said.contains("\"OpenRouter\" (online service, connected, "), "{said}");
    let (chat, _) = i.does("look_in_prometheus", json!({ "what": "models", "words": "qwen4" })).await;
    let said = i.found(&chat).await;
    assert!(said.contains("answers here"), "{said}");

    let (_, step) = i.does("change_in_prometheus", json!({ "what": "setting", "name": "model_for_new_conversations", "to": "qwen4" })).await;
    assert_eq!((&step["state"], &i.start().await["settings"]["model"]), (&json!("done"), &json!(QWEN)));
    let (_, step) = i.does("change_in_prometheus", json!({ "what": "model", "name": "this", "field": "favourite", "to": "true" })).await;
    assert_eq!(i.start().await["favourites"], json!([QWEN]));
    i.undo(&step).await;
    assert_eq!(i.start().await["favourites"], json!([]));

    // what a local model answered stays here, unless the person says otherwise
    let (chat, step) = i.asks("change_in_prometheus", json!({ "what": "conversation", "field": "model", "to": "gemma-4-31b" })).await;
    assert_eq!((&step["shown"]["ask"]["what"], &step["shown"]["ask"]["service"]), (&json!("to_cloud"), &json!("OpenRouter")));
    let refused = i.reply(&chat, &step, json!({ "yes": false })).await;
    assert_eq!((&refused["state"], &i.0.chat(&chat).await["chat"]["model"]), (&json!("refused"), &json!(QWEN)));

    let (chat, step) = i.asks("remove_from_prometheus", json!({ "what": "connector", "names": ["OpenRouter"], "how": "delete" })).await;
    i.reply(&chat, &step, json!({ "yes": true })).await;
    assert!(!i.0.call("sources", json!({})).await.to_string().contains("OpenRouter"));
}

#[tokio::test(flavor = "multi_thread")]
async fn writing_in_an_archived_conversation_brings_it_back() {
    let i = Inside::new().await;
    let chat = i.talked("Hello").await;
    i.0.call("change_chat", json!({ "id": chat, "archived": true })).await;
    assert_eq!(i.0.chat(&chat).await["chat"]["archived"], true);
    i.0.ask(Some(&chat), QWEN, "Still there?").await;
    i.0.done(&chat).await;
    assert_eq!(i.0.chat(&chat).await["chat"]["archived"], false);
}
