//! A game or an app that is built in a plain chat: it gets a folder of its own, and the tools of a project.

mod common;

use common::game::asking;
use common::{builds, open, Trial, QWEN};
use prometheus_core::events::Event;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::Ordering::Relaxed;

const PAGE: &str = "<!DOCTYPE html>\n<title>Dragon cards</title>\n<p>One</p>\n";

/// With models that have room for the tools and the files.
async fn trial() -> Trial {
    let t = Trial::new(&["strata"]).await;
    t.world.state.wide.store(32_768, Relaxed);
    t.call("sources", json!({})).await;
    t
}

fn uses(steps: &[(&str, Value)]) -> String {
    let all: Vec<String> = steps.iter().map(|(name, inputs)| format!("{name} {inputs}")).collect();
    format!("Use: {}", all.join(" then "))
}

fn page(words: &str) -> Value {
    json!({ "path": "index.html", "text": words })
}

/// Asks for a new card game, whose page the model writes.
async fn begin(t: &Trial) -> String {
    let id = t.ask(None, QWEN, &format!("/build-game Make me a card game with dragons. {}", uses(&[("write_file", page(PAGE))]))).await;
    let m = t.done(&id).await;
    assert_eq!((m["state"].as_str(), m["steps"][0]["tool"].as_str()), (Some("done"), Some("write_file")), "{m}");
    id
}

async fn folder(t: &Trial, chat: &str) -> Option<PathBuf> {
    t.chat(chat).await["chat"]["folder"].as_str().map(PathBuf::from)
}

/// What the model was told last, all of it.
fn told(t: &Trial) -> String {
    t.world.state.questions("strata").last().unwrap()["messages"].to_string()
}

/// The path and the words of each version, the oldest first.
async fn versions(t: &Trial, chat: &str) -> Vec<(String, String)> {
    let c = t.chat(chat).await;
    c["versions"].as_array().unwrap().iter().map(|v| (v["name"].as_str().unwrap().into(), v["content"].as_str().unwrap().into())).collect()
}

fn tools(t: &Trial) -> Vec<String> {
    let all = t.world.state.asked.lock().unwrap();
    all.iter().rfind(|(_, b)| b["tools"].is_array()).map_or(vec![], |(_, b)| b["tools"].as_array().unwrap().iter().map(|t| t["function"]["name"].as_str().unwrap().into()).collect())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_game_in_a_plain_chat_gets_its_own_folder() {
    let t = trial().await;
    let id = begin(&t).await;
    let at = folder(&t, &id).await.unwrap();
    assert_eq!(at.canonicalize().unwrap(), builds(t.folder.path()).canonicalize().unwrap().join("Card game"));
    // written the way people do, also on Windows
    assert!(!at.to_string_lossy().starts_with(r"\\?\"));
    assert_eq!(fs::read_to_string(at.join("index.html")).unwrap(), PAGE);
    assert_eq!(versions(&t, &id).await, [("index.html".into(), PAGE.into())]);
    let had = tools(&t);
    assert!(["read_file", "edit_file", "try_page", "run"].iter().all(|n| had.iter().any(|h| h == n)) && !had.iter().any(|h| h == "start_building"), "{had:?}");
    // a change in the next question goes into the same file, and is the next version of it
    t.ask(Some(&id), QWEN, &uses(&[("edit_file", json!({ "path": "index.html", "old_text": "One", "new_text": "Two" }))])).await;
    let m = t.done(&id).await;
    assert_eq!(m["steps"][0]["state"], "done", "{m}");
    let now = PAGE.replace("One", "Two");
    assert_eq!(fs::read_to_string(at.join("index.html")).unwrap(), now);
    assert_eq!(versions(&t, &id).await, [("index.html".to_string(), PAGE.to_string()), ("index.html".into(), now.clone())]);
    // the person takes the change back, and wants it again
    t.call("undo_changes", json!({ "id": m["id"], "edited": "ask" })).await;
    assert_eq!((fs::read_to_string(at.join("index.html")).unwrap(), versions(&t, &id).await.len()), (PAGE.into(), 1));
    t.call("undo_changes", json!({ "id": m["id"], "back": true, "edited": "ask" })).await;
    assert_eq!((fs::read_to_string(at.join("index.html")).unwrap(), versions(&t, &id).await.pop().unwrap().1), (now.clone(), now));
    // the files stay when the chat goes
    t.call("delete_chat", json!({ "id": id })).await;
    assert!(at.join("index.html").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_folder_that_nothing_came_into_goes_again() {
    let t = trial().await;
    let id = t.ask(None, QWEN, "/build-game Make me a card game. Write this: Which cards do you like?").await;
    t.done(&id).await;
    assert_eq!((folder(&t, &id).await, fs::read_dir(builds(t.folder.path())).unwrap().count()), (None, 0));
    // after clarification the model can start the workspace itself
    t.ask(Some(&id), QWEN, &format!("Dragons. {}", uses(&[("start_building", json!({"name":"Dragons"})), ("write_file", page(PAGE))]))).await;
    t.done(&id).await;
    assert!(folder(&t, &id).await.unwrap().join("index.html").exists());
    // other questions have nothing to do with it
    let id = t.ask(None, QWEN, "What is a good card game?").await;
    t.done(&id).await;
    assert!(folder(&t, &id).await.is_none() && tools(&t).contains(&"start_building".into()));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_model_can_begin_one_by_itself() {
    let t = trial().await;
    let id = t.ask(None, QWEN, &format!("My plants need water. {}", uses(&[("start_building", json!({ "name": "plant: helper" })), ("write_file", page(PAGE))]))).await;
    let m = t.done(&id).await;
    assert_eq!((m["steps"][0]["state"].as_str(), m["steps"][1]["state"].as_str()), (Some("done"), Some("done")), "{m}");
    let at = folder(&t, &id).await.unwrap();
    assert_eq!(m["steps"].as_array().unwrap().len(), 2, "{m}");
    assert!(at.ends_with("Plant helper") && at.join("index.html").exists());
    assert_eq!((versions(&t, &id).await.len(), m["changes"]["changes"].as_array().unwrap().len()), (1, 1));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_branch_goes_on_in_a_folder_of_its_own() {
    let t = trial().await;
    let id = begin(&t).await;
    let first = folder(&t, &id).await.unwrap();
    let last = t.chat(&id).await["messages"].as_array().unwrap().last().unwrap()["id"].clone();
    let branch = t.call("branch", json!({ "id": last })).await["chat"]["id"].as_str().unwrap().to_string();
    assert!(folder(&t, &branch).await.is_none());
    t.ask(Some(&branch), QWEN, &uses(&[("edit_file", json!({ "path": "index.html", "old_text": "One", "new_text": "Three" }))])).await;
    let m = t.done(&branch).await;
    assert_eq!(m["steps"][0]["state"], "done", "{m}");
    let own = folder(&t, &branch).await.unwrap();
    assert!(own != first && fs::read_to_string(own.join("index.html")).unwrap().contains("Three"));
    assert_eq!(fs::read_to_string(first.join("index.html")).unwrap(), PAGE);
    assert_eq!((versions(&t, &branch).await.len(), versions(&t, &id).await.len()), (2, 1));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_folder_that_is_gone_comes_back_with_its_files() {
    let mut t = trial().await;
    let id = begin(&t).await;
    let at = folder(&t, &id).await.unwrap();
    fs::remove_dir_all(&at).unwrap();
    t.app.close().await;
    t.app = open(t.folder.path(), &t.world, &t.events);
    t.call("sources", json!({})).await;
    t.ask(Some(&id), QWEN, &uses(&[("read_file", json!({ "path": "index.html" }))])).await;
    let m = t.done(&id).await;
    assert_eq!(m["steps"][0]["state"], "done", "{m}");
    assert_eq!(fs::read_to_string(folder(&t, &id).await.unwrap().join("index.html")).unwrap(), PAGE);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_deleted_file_is_put_away_and_can_come_back() {
    let t = trial().await;
    let id = begin(&t).await;
    t.ask(Some(&id), QWEN, &uses(&[("write_file", json!({ "path": "old.js", "text": "1" }))])).await;
    t.done(&id).await;
    t.ask(Some(&id), QWEN, &uses(&[("delete", json!({ "path": "old.js", "why": "not used" }))])).await;
    let m = t.until(&id, |m, _| asking(m).is_some()).await;
    t.call("reply", json!({ "id": asking(&m).unwrap()["id"], "yes": true })).await;
    let m = t.done(&id).await;
    let away = async || t.call("creations", json!({ "from": 0 })).await["marked"].as_array().unwrap().iter().filter(|c| c["deleted"] == true).count();
    assert_eq!(away().await, 1);
    t.call("undo_changes", json!({ "id": m["id"], "edited": "ask" })).await;
    assert!(folder(&t, &id).await.unwrap().join("old.js").exists());
    assert_eq!(away().await, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_without_a_folder_builds_in_the_same_way() {
    let t = trial().await;
    let project = t.call("save_project", json!({ "name": "Ideas" })).await["id"].clone();
    let text = format!("/build-app Build me a budget app. {}", uses(&[("write_file", page(PAGE))]));
    let id = t.call("ask", json!({ "projectId": project, "text": text, "model": QWEN, "effort": "off" })).await["chat"]["id"].as_str().unwrap().to_string();
    t.done(&id).await;
    assert!(folder(&t, &id).await.unwrap().ends_with("Budget app"));
    let all = t.call("projects", json!({})).await;
    assert!(all.as_array().unwrap().iter().all(|p| p["folder"].is_null()), "{all}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_model_without_room_writes_it_in_its_answer() {
    let t = Trial::new(&["strata"]).await;
    let id = t.ask(None, QWEN, "Make me a card game with dragons. Write this: Well.").await;
    t.done(&id).await;
    let had = tools(&t);
    assert!(folder(&t, &id).await.is_none() && !had.iter().any(|h| h == "start_building" || h == "write_file"), "{had:?}");
    assert!(!builds(t.folder.path()).exists() || fs::read_dir(builds(t.folder.path())).unwrap().count() == 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_page_is_seen_while_it_is_written() {
    let t = trial().await;
    let id = t.ask(None, QWEN, &format!("Make me a card game. Use: start_building {{\"name\":\"Dragons\"}} then slow write_file {}", page(PAGE))).await;
    // whoever opens the chat meanwhile gets what there is
    let half = async || {
        let c = t.chat(&id).await;
        c["running"]["page"].as_object().map(|p| (p["path"].clone(), p["text"].as_str().unwrap().to_string()))
    };
    common::wait_for("a part of the page", async || half().await.is_some_and(|(path, text)| path == "index.html" && PAGE.starts_with(&text))).await;
    let m = t.done(&id).await;
    let mut seen = String::new();
    for e in t.events.lock().unwrap().iter() {
        if let Event::Page { chat_id, message_id, path, at, text } = e {
            assert_eq!((chat_id.as_str(), json!(message_id), path.as_str(), *at), (id.as_str(), m["id"].clone(), "index.html", seen.encode_utf16().count()));
            seen += text;
        }
    }
    assert!(seen.len() > 15 && PAGE.starts_with(&seen), "{seen}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_by_hand_goes_into_the_file() {
    let t = trial().await;
    let id = begin(&t).await;
    let at = folder(&t, &id).await.unwrap().join("index.html");
    let creation = t.chat(&id).await["versions"][0]["creation"].clone();
    let by_hand = |before: &str, words: &str| json!({ "chatId": id, "title": "", "text": "I changed it.", "said": "Changed.", "built": { "id": creation, "before": before, "words": words } });
    let mine = PAGE.replace("One", "Mine");
    t.call("ready", by_hand(PAGE, &mine)).await;
    assert_eq!((fs::read_to_string(&at).unwrap(), versions(&t, &id).await.pop().unwrap().1), (mine.clone(), mine.clone()));
    // the file is another one by now, and nothing of it is lost
    assert_eq!(t.code("ready", by_hand(PAGE, "other")).await, "file_changed");
    assert_eq!(fs::read_to_string(&at).unwrap(), mine);
}

#[tokio::test(flavor = "multi_thread")]
async fn another_chat_of_the_project_changes_the_same_file() {
    let t = trial().await;
    let project = t.call("save_project", json!({ "name": "Ideas" })).await["id"].clone();
    let ask = async |text: String| t.call("ask", json!({ "projectId": project, "text": text, "model": QWEN, "effort": "off" })).await["chat"]["id"].as_str().unwrap().to_string();
    let first = ask(format!("/build-game Make me a card game. {}", uses(&[("write_file", page(PAGE))]))).await;
    t.done(&first).await;
    let at = folder(&t, &first).await.unwrap().join("index.html");
    let creation = t.chat(&first).await["versions"][0]["creation"].clone();
    let second = ask(uses(&[("change_project_file", json!({ "name": "index.html", "old_text": "One", "new_text": "Two" }))])).await;
    // stands for the screen, which knows what there is
    let screen = async {
        let mut n = 0;
        loop {
            let next = || t.events.lock().unwrap().iter().filter_map(|e| if let Event::Creations { ask, whole, .. } = e { Some((ask.clone(), whole.is_some())) } else { None }).nth(n);
            common::wait_for("a question to the screen", async || next().is_some()).await;
            let (ask, whole) = next().unwrap();
            let page = json!({ "id": creation, "name": "index.html", "named": true, "kind": "Page", "is": "web", "language": "html", "chatId": first, "at": 1, "shared": true, "content": whole.then_some(PAGE) });
            t.call("creations_found", json!({ "ask": ask, "all": [page] })).await;
            n += 1;
        }
    };
    let m = tokio::select! { m = t.done(&second) => m, () = screen => unreachable!() };
    assert_eq!(m["steps"][0]["state"], "done", "{m}");
    assert_eq!(fs::read_to_string(&at).unwrap(), PAGE.replace("One", "Two"));
    t.call("undo_step", json!({ "id": m["steps"][0]["id"] })).await;
    assert_eq!(fs::read_to_string(&at).unwrap(), PAGE);
}

#[tokio::test(flavor = "multi_thread")]
async fn games_in_a_folder_get_only_optional_pieces() {
    let t = trial().await;
    for words in ["Make me a jumping game with a frog.", "Make me a dungeon crawler with quests."] {
        let id = t.ask(None, QWEN, &format!("{words} {}", uses(&[("start_building", json!({"name":"Frog"})), ("write_file", page(PAGE))]))).await;
        t.done(&id).await;
        assert_eq!(fs::read_to_string(folder(&t, &id).await.unwrap().join("index.html")).unwrap(), PAGE);
        assert!(told(&t).contains("opens index.html") && !told(&t).contains("makeGame("), "{words}");
    }
    let id = t.ask(None, QWEN, "Make me a rogue-lite. Use: start_building {\"name\":\"Rooms\"}").await;
    t.done(&id).await;
    assert!(told(&t).contains("game-map.js") && told(&t).contains("opens index.html"));
    assert!(tools(&t).contains(&"write_file".to_string()));
    for request in t.world.state.questions("strata") {
        let all = request.to_string();
        for old in ["makeGame(", "game-kit", "make-a-game", "starters/", "the kit"] {
            assert!(!all.contains(old), "{all}");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn ordinary_words_never_start_a_workspace_or_a_plan() {
    let t = trial().await;
    for request in [
        "Do not build the game yet. Create a roadmap.",
        "Do not build a game yet. Create a roadmap.",
        "Create a roadmap for a game.",
        "Explain how to fix this bug.",
        "Fix this small bug.",
        "Build a complete game.",
        "Ne crée pas de jeu. Fais une feuille de route.",
        "Explain this example: /build-app Make an app.",
    ] {
        let id = t.ask(None, QWEN, request).await;
        let m = t.done(&id).await;
        assert_eq!(m["state"], "done", "{request}: {m}");
        assert_eq!(m["steps"], json!([]), "{request}: {m}");
        assert!(folder(&t, &id).await.is_none());
        let sent = told(&t);
        for instruction in ["Verification checklist.", "call ask_person first", "You write all of the code."] {
            assert!(!sent.contains(instruction), "{request}: {instruction}");
        }
    }
    assert!(!builds(t.folder.path()).exists() || fs::read_dir(builds(t.folder.path())).unwrap().count() == 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn existing_work_is_context_and_a_small_fix_can_be_direct() {
    let t = trial().await;
    let id = begin(&t).await;
    let path = folder(&t, &id).await.unwrap().join("index.html");
    for q in ["Show me the roadmap.", "Explain how this feature works.", "Do not build a game yet. Create a roadmap."] {
        t.ask(Some(&id), QWEN, q).await;
        let m = t.done(&id).await;
        assert_eq!(m["steps"], json!([]), "{q}: {m}");
        assert_eq!(fs::read_to_string(&path).unwrap(), PAGE);
    }
    t.ask(Some(&id), QWEN, &format!("Fix this small bug. {}", uses(&[("edit_file", json!({"path":"index.html","old_text":"One","new_text":"Two"}))]))).await;
    let m = t.done(&id).await;
    assert_eq!(m["steps"][0]["tool"], "edit_file", "{m}");
    assert_eq!(m["steps"].as_array().unwrap().len(), 1, "{m}");
    assert_eq!(fs::read_to_string(path).unwrap(), PAGE.replace("One", "Two"));
}

#[tokio::test]
async fn model_size_and_an_earlier_example_do_not_hide_workspace_tools() {
    let t = trial().await;
    let model = "strata::gemma4-12b";
    let id = t.ask(None, model, &format!("Write this: Example.\n\n```html example.html\n{PAGE}\n```")).await;
    assert!(t.done(&id).await["body"].as_str().unwrap().contains("Dragon cards"));
    t.ask(Some(&id), model, "Explain this example.").await;
    let m = t.done(&id).await;
    assert!(tools(&t).iter().any(|name| name == "start_building"));
    assert_eq!(m["steps"], json!([]));
    assert!(folder(&t, &id).await.is_none());
}
