//! Boundaries between chats, providers and the person's saved work.
mod common;
use common::*;
use common::game::asking;
use serde_json::json;
use std::io::Read;

const ONLINE: &str = "openrouter::google/gemma-4-31b:free";
const READ: &str = r#"Use: look_in_prometheus {"what":"memory"}"#;

#[tokio::test(flavor = "multi_thread")]
async fn paused_and_project_facts_stay_out_of_unrelated_calls() {
    let t = Trial::new(&["strata"]).await;
    t.connect_online().await;
    let project = t.call("save_project", json!({"name":"Sail"})).await;
    t.call("write_fact", json!({"kind":"project","projectId":project["id"],"text":"PrivateSail"})).await;
    t.call("write_fact", json!({"kind":"you","text":"LocalMarker"})).await;
    t.call("set", json!({"key":"memoryCloud","value":true})).await;
    let outside = t.ask(None, ONLINE, READ).await;
    let reply = t.done(&outside).await;
    assert!(!reply.to_string().contains("PrivateSail"));
    assert!(reply["body"].as_str().unwrap().contains("LocalMarker"));
    t.call("set", json!({"key":"memory","value":false})).await;
    for model in [QWEN, ONLINE] {
        let id = t.ask(None, model, READ).await;
        let answer = t.done(&id).await;
        assert_eq!(answer["steps"][0]["state"], "failed");
        assert!(!answer.to_string().contains("LocalMarker"));
    }
    t.call("set", json!({"key":"memoryCloud","value":false})).await;
    t.ask(Some(&outside), ONLINE, "Next question").await;
    t.done(&outside).await;
    let requests = t.world.state.questions("online");
    let last = requests.last().unwrap()["messages"].to_string();
    assert!(last.contains("Next question") && !last.contains("LocalMarker"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_local_memory_result_is_not_replayed_to_a_cloud_model() {
    let t = Trial::new(&["strata"]).await;
    t.connect_online().await;
    t.call("write_fact", json!({"kind":"you","text":"LocalMarker"})).await;
    let id = t.ask(None, QWEN, READ).await;
    assert!(t.done(&id).await["body"].as_str().unwrap().contains("LocalMarker"));
    t.ask(Some(&id), ONLINE, "Next question").await;
    t.done(&id).await;
    let calls = t.world.state.questions("online");
    assert!(!calls.is_empty());
    assert!(calls.iter().all(|q| !q["messages"].to_string().contains("LocalMarker")));
}

#[tokio::test(flavor = "multi_thread")]
async fn undo_keeps_an_edited_first_turn() {
    let t = Trial::new(&["strata"]).await;
    t.call("set", json!({"key":"askFirst","value":"never"})).await;
    let chat = t.ask(None, QWEN, r#"Use: add_to_prometheus {"what":"conversation","text":"Hello"}"#).await;
    let step = t.done(&chat).await["steps"][0].clone();
    let id = step["shown"]["go"]["chat"].as_str().unwrap();
    t.done(id).await;
    let first = t.chat(id).await["messages"][0]["id"].clone();
    t.call("again", json!({"messageId":first,"text":"My revision","model":QWEN,"effort":"off"})).await;
    t.done(id).await;
    assert_eq!(t.code("undo_step", json!({"id":step["id"]})).await, "undo_late");
    assert_eq!(t.chat(id).await["messages"][0]["body"], "My revision");
}

#[tokio::test]
async fn undo_keeps_a_chat_with_another_answer() {
    let t = Trial::new(&["strata"]).await;
    t.call("set", json!({"key":"askFirst","value":"never"})).await;
    let chat = t.ask(None, QWEN, r#"Use: add_to_prometheus {"what":"conversation","text":"Hello"}"#).await;
    let step = t.done(&chat).await["steps"][0].clone();
    let id = step["shown"]["go"]["chat"].as_str().unwrap();
    let answer = t.done(id).await["id"].clone();
    // no person is quicker than this
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    t.call("again", json!({"messageId":answer,"model":QWEN,"effort":"off"})).await;
    t.done(id).await;
    assert_eq!(t.code("undo_step", json!({"id":step["id"]})).await, "undo_late");
}

#[tokio::test]
async fn exports_preserve_neighbours_and_exclude_restart_drafts() {
    let t = Trial::new(&[]).await;
    let part = t.folder.path().join("all.part");
    let zip = part.with_extension("zip");
    std::fs::write(&part, "original").unwrap();
    t.call("set", json!({"key":"back","value":{"words":{"chat":"DraftMarker"}}})).await;
    t.call("save_drafts", json!({"new":{"words":"DesktopDraftMarker"}})).await;
    assert!(!t.call("start", json!({})).await.to_string().contains("DraftMarker"));
    assert!(t.call("recover_drafts", json!({})).await.to_string().contains("DraftMarker"));
    t.app.export(&zip).await.unwrap();
    assert_eq!(std::fs::read_to_string(part).unwrap(), "original");
    let mut z = zip::ZipArchive::new(std::fs::File::open(zip).unwrap()).unwrap();
    let mut data = String::new();
    z.by_name("everything.json").unwrap().read_to_string(&mut data).unwrap();
    assert!(!data.contains("DraftMarker"));
}

#[tokio::test(flavor = "multi_thread")]
async fn enabling_automatic_updates_needs_a_yes() {
    let t = Trial::new(&["strata"]).await;
    t.call("set", json!({"key":"updates","value":false})).await;
    let chat = t.ask(None, QWEN, r#"Use: change_in_prometheus {"what":"setting","name":"automatic_updates","to":"on"}"#).await;
    let m = t.until(&chat, |m, _| asking(m).is_some()).await;
    let step = asking(&m).unwrap();
    assert_eq!(step["shown"]["ask"]["what"], "automatic_updates");
    t.call("reply", json!({"id":step["id"],"yes":false})).await;
    t.done(&chat).await;
    assert_eq!(t.call("start", json!({})).await["settings"]["updates"], false);
}

#[tokio::test(flavor = "multi_thread")]
async fn cloud_starts_after_local_history_and_keeps_its_own_followups() {
    let t = Trial::new(&["strata"]).await;
    t.connect_online().await;
    let f = t.call("add_file", json!({ "name": "local.md", "mime": "text/markdown", "size": 12, "text": "PrivateNotes" })).await;
    let v = t.call("ask", json!({ "text": "Write this: LocalOnly", "files": [f["id"]], "model": QWEN, "effort": "off" })).await;
    let id = v["chat"]["id"].as_str().unwrap();
    t.done(id).await;
    for words in ["CloudFirst", "CloudSecond"] {
        t.ask(Some(id), ONLINE, words).await;
        t.done(id).await;
    }
    let requests = t.world.state.questions("online");
    for q in &requests {
        let messages = q["messages"].to_string();
        assert!(!messages.contains("LocalOnly") && !messages.contains("PrivateNotes") && !messages.contains("local.md"));
    }
    let last = requests.last().unwrap()["messages"].to_string();
    assert!(last.contains("CloudFirst") && last.contains("CloudSecond"));
    assert!(t.chat(id).await["messages"].to_string().contains("LocalOnly"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_local_reply_cannot_reintroduce_a_deleted_fact_online() {
    let t = Trial::new(&["ollama"]).await;
    t.connect_online().await;
    t.call("set", json!({"key":"memoryCloud","value":false})).await;
    t.call("write_fact", json!({"kind":"you","text":"You live in Sampletown867."})).await;
    let id = t.ask(None, GEMMA, "Where do I live today?").await;
    let first = t.done(&id).await;
    assert!(first["body"].as_str().unwrap().contains("Sampletown867"));
    t.call("delete_facts", json!({})).await;
    let branch = t.call("branch", json!({"id":first["id"]})).await;
    for chat in [id.as_str(), branch["chat"]["id"].as_str().unwrap()] {
        t.ask(Some(chat), ONLINE, "Tell me about trees.").await;
        let reply = t.done(chat).await;
        t.call("again", json!({"messageId":reply["id"], "model":ONLINE, "effort":"off"})).await;
        t.done(chat).await;
    }
    let requests = t.world.state.questions("online");
    assert!(requests.len() >= 4);
    for request in &requests {
        let messages = request["messages"].to_string();
        assert!(!messages.contains("Sampletown867") && !messages.contains("Where do I live today?"));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn cloud_retries_keep_only_authorized_attachments_on_either_branch() {
    use std::sync::atomic::Ordering::SeqCst;
    let t = Trial::new(&["strata"]).await;
    t.connect_online().await;
    t.call("set", json!({"key":"memoryCloud","value":false})).await;
    t.call("write_fact", json!({"kind":"you","text":"LocalFact810"})).await;
    let private = t.call("add_file", json!({"name":"Local811.md","mime":"text/markdown","size":12,"text":"LocalFile812"})).await;
    let shared = t.call("add_file", json!({"name":"Shared813.md","mime":"text/markdown","size":13,"text":"SharedFile814"})).await;
    let start = t.call("ask", json!({"model":QWEN,"effort":"off","files":[private["id"]],"text":"Write this: Local815"})).await;
    let id = start["chat"]["id"].as_str().unwrap();
    let first = t.done(id).await;
    let branch = t.call("branch", json!({"id":first["id"]})).await;
    for chat in [id, branch["chat"]["id"].as_str().unwrap()] {
        t.call("ask", json!({"chatId":chat,"model":ONLINE,"effort":"off","files":[shared["id"]],"text":"Summarize Shared813."})).await;
        t.done(chat).await;
        t.world.state.busy_after_tool.store(1, SeqCst);
        t.ask(Some(chat), ONLINE, r#"Use: look_in_prometheus {"what":"projects","words":"Boat"}"#).await;
        assert_eq!(t.done(chat).await["state"], "done");
        assert_eq!(t.world.state.busy_after_tool.load(SeqCst), 0);
        t.ask(Some(chat), QWEN, "Write this: Back816").await;
        t.done(chat).await;
        assert!(t.world.state.questions("strata").last().unwrap().to_string().contains("Local815"));
        t.ask(Some(chat), ONLINE, "Write this: Fresh817").await;
        t.done(chat).await;
    }
    let attempts = t.world.state.online_attempts.lock().unwrap();
    let mut retries = 0;
    for request in attempts.iter() {
        let body = request.to_string();
        for marker in ["LocalFact810", "Local811", "LocalFile812", "Local815", "Back816"] {
            assert!(!body.contains(marker), "{marker} in {body}");
        }
        if body.contains("Fresh817") {
            assert!(!body.contains("SharedFile814"));
        } else {
            assert!(body.contains("SharedFile814"));
        }
        if request["messages"].as_array().unwrap().last().unwrap()["role"] == "tool" {
            retries += 1;
        }
    }
    assert_eq!(retries, 4);
}

#[tokio::test(flavor = "multi_thread")]
async fn cloud_cannot_resume_a_local_task_list() {
    let t = Trial::new(&["strata"]).await;
    t.connect_online().await;
    let project = t.call("save_project", json!({"name":"Sail"})).await;
    let file = t.call("add_file", json!({"name":"Public.md","mime":"text/plain","size":4,"text":"Boat"})).await;
    t.call("add_project_file", json!({"id":project["id"],"file":file["id"]})).await;
    let text = r#"Use: to_do {"steps":["Paint","LocalStep901","LocalStep902"]}"#;
    let started = t.call("ask", json!({"projectId":project["id"],"model":QWEN,"effort":"off","text":text})).await;
    let id = started["chat"]["id"].as_str().unwrap();
    assert_eq!(t.done(id).await["steps"][0]["state"], "done");
    t.ask(Some(id), ONLINE, r#"Use: to_do {"done":[1]}"#).await;
    let answer = t.done(id).await;
    assert_eq!(answer["steps"][0]["tool"], "to_do");
    let requests = t.world.state.online_attempts.lock().unwrap();
    assert!(requests.len() >= 2);
    assert!(!requests.iter().any(|r| r.to_string().contains("LocalStep90")));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_chat_build_is_not_an_authorized_project_folder() {
    let t = Trial::new(&["strata"]).await;
    t.world.state.wide.store(32_768, std::sync::atomic::Ordering::Relaxed);
    t.call("sources", json!({})).await;
    t.connect_online().await;
    let id = t.ask(None, QWEN, r#"Make me an app. Points: LocalGoal931
Use: start_building {"name":"clock"} then write_file {"path":"clock.js","text":"const secret = 'LocalCode932'"}"#).await;
    assert_eq!(t.done(&id).await["steps"][1]["state"], "done");
    t.ask(Some(&id), ONLINE, r#"Use: read_file {"path":"clock.js"}"#).await;
    t.done(&id).await;
    let attempts = t.world.state.online_attempts.lock().unwrap();
    assert!(!attempts.is_empty());
    for r in attempts.iter() {
        assert!(!r.to_string().contains("LocalCode932") && !r.to_string().contains("LocalGoal931"));
        assert!(!r["tools"].to_string().contains("\"read_file\""));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn cloud_clarification_does_not_inherit_the_local_build_wish() {
    let t = Trial::new(&["strata"]).await;
    t.connect_online().await;
    let id = t.ask(None, QWEN, "Make me an app for LocalWish941.\nWrite this: What color?").await;
    assert!(t.done(&id).await["body"].as_str().unwrap().trim_end().ends_with('?'));
    t.ask(Some(&id), ONLINE, "Blue942").await;
    let first = t.whole(&id).await;
    t.call("again", json!({"messageId":first["id"], "model":ONLINE, "effort":"off"})).await;
    t.whole(&id).await;
    let attempts = t.world.state.online_attempts.lock().unwrap();
    assert!(attempts.len() >= 2);
    for r in attempts.iter() {
        let body = r.to_string();
        assert!(body.contains("Blue942") && !body.contains("LocalWish941") && !body.contains("What color?"));
        assert!(!body.contains("Somebody asks for a game or an app."));
    }
}
