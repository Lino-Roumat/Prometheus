//! The core may commit a question before the desktop receives the response.
mod common;
use common::{open, Trial, QWEN};
use serde_json::json;

#[tokio::test]
async fn edits_between_commit_and_reply_survive_reopening_the_database() {
    let mut t = Trial::new(&["strata"]).await;
    t.call("save_drafts", json!({"new":{"words":"first","after":"","begin":true}})).await;
    let sent = t.call("ask", json!({"model":QWEN,"effort":"off","text":"first","desktopDraft":"new"})).await;
    let id = sent["chat"]["id"].as_str().unwrap();
    // The composer still shows the original input. The desktop has not seen the chat ID yet.
    t.call("save_drafts", json!({"new":{"words":"first second","after":"second"}})).await;
    t.done(id).await;
    t.app.close().await;
    t.app = open(t.folder.path(), &t.world, &t.events);
    assert_eq!(t.call("recover_drafts", json!({"desktop":true})).await["words"], json!({(id):"second"}));
    assert_eq!(t.chat(id).await["messages"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn home_project_and_chat_drafts_are_private_and_follow_deletion() {
    let mut t = Trial::new(&["strata"]).await;
    let project = t.call("save_project", json!({"name":"Boat"})).await;
    let p = project["id"].as_str().unwrap();
    let side = format!("new:{p}");
    // until 1.43 the page of a project had a box for its main chat, and its words are under the project
    let opened = t.call("ask", json!({"model":QWEN,"effort":"off","text":"hello","projectId":p})).await;
    let id = opened["chat"]["id"].as_str().unwrap();
    t.done(id).await;
    let changes = json!({"new":{"words":"  private draft\n"},(p):{"words":"old"},(&side):{"words":"side"},(id):{"words":"next"}});
    t.call("save_drafts", changes.clone()).await;
    assert!(!t.call("start", json!({})).await.to_string().contains("private draft"));
    assert!(t.try_call("save_drafts", json!({"new":{"words":"bad","files":["path"]}})).await.is_err());
    t.app.close().await;
    t.app = open(t.folder.path(), &t.world, &t.events);
    assert_eq!(t.call("recover_drafts", json!({"desktop":true})).await["words"],
        json!({"new":"  private draft\n",(&side):"old\n\nside",(id):"next"}));
    t.call("delete_chat", json!({"id":id})).await;
    let recovered = t.call("recover_drafts", json!({"desktop":true})).await;
    assert!(recovered["words"].get(id).is_none());
    assert_eq!(recovered["words"][&side], "old\n\nside");
    t.call("delete_project", json!({"id":p})).await;
    t.call("save_drafts", changes).await; // a delayed write from before deletion
    assert_eq!(t.call("recover_drafts", json!({"desktop":true})).await["words"], json!({"new":"  private draft\n"}));
    t.call("save_drafts", json!({"new":{"words":""}})).await;
    assert_eq!(t.call("recover_drafts", json!({"desktop":true})).await["words"], json!({}));
}

#[tokio::test]
async fn only_an_accepted_desktop_send_consumes_its_draft() {
    let t = Trial::new(&["strata"]).await;
    let id = t.ask(None, QWEN, "start").await;
    t.done(&id).await;
    t.call("save_drafts", json!({(&id):{"words":"hello","after":"","begin":true}})).await;
    assert!(t.try_call("ask", json!({"chatId":id,"text":"hello","model":"missing","effort":"off","desktopDraft":id})).await.is_err());
    t.ask(Some(&id), QWEN, "hello").await; // same words sent from another screen
    t.done(&id).await;
    assert_eq!(t.call("recover_drafts", json!({"desktop":true})).await["words"][&id], "hello");
    t.call("save_drafts", json!({(&id):{"words":"hello again","after":"again"}})).await;
    t.call("ask", json!({"chatId":id,"text":"hello","model":QWEN,"effort":"off","desktopDraft":id})).await;
    t.done(&id).await;
    assert_eq!(t.call("recover_drafts", json!({"desktop":true})).await["words"][&id], "again");
}

#[tokio::test]
async fn update_snapshot_wins_once_and_does_not_restore_deleted_chats() {
    let t = Trial::new(&[]).await;
    t.call("save_drafts", json!({"new":{"words":"earlier"}})).await;
    t.call("set", json!({"key":"back","value":{"from":"1.28.4","words":{"new":"latest","deleted":"old"}}})).await;
    let restart = t.call("recover_drafts", json!({"desktop":true})).await;
    assert_eq!(restart["back"]["from"], "1.28.4");
    assert_eq!(restart["words"], json!({"new":"latest"}));
    t.call("save_drafts", json!({"new":{"words":"changed"}})).await;
    let again = t.call("recover_drafts", json!({"desktop":true})).await;
    assert!(again["back"].is_null());
    assert_eq!(again["words"], json!({"new":"changed"}));
}

#[tokio::test]
async fn only_the_desktop_new_chat_can_retire_its_setup_request() {
    let t = Trial::new(&["strata"]).await;
    let words = "Audit https://github.com/lino/boat";
    t.call("repo_request", json!({"words":words})).await;
    let phone = t.ask(None, QWEN, words).await;
    t.done(&phone).await;
    assert_eq!(t.call("repo_request", json!({})).await, words);
    let pc = t.call("ask", json!({"text":words,"model":QWEN,"effort":"off","desktopDraft":"new"})).await;
    t.done(pc["chat"]["id"].as_str().unwrap()).await;
    assert!(t.call("repo_request", json!({})).await.is_null());
}

#[tokio::test]
async fn restart_keeps_only_the_unsent_files_even_when_delivery_is_pending() {
    let mut t = Trial::new(&["strata"]).await;
    let add = |name| t.call("add_file", json!({"name":name,"mime":"text/plain","text":"private","size":7}));
    let a = add("first.txt").await;
    let b = add("later.txt").await;
    t.call("save_drafts", json!({"new":{"words":"","ids":[a["id"],b["id"]]}})).await;
    t.app.close().await;
    t.app = open(t.folder.path(), &t.world, &t.events);
    let initial = t.call("recover_drafts", json!({"desktop":true})).await;
    assert_eq!(initial["files"]["new"], json!([a,b]));
    assert!(!t.call("start", json!({})).await.to_string().contains("later.txt"));
    t.call("save_drafts", json!({"new":{"words":"first","ids":[a["id"],b["id"]],"remaining":[b["id"]],"after":"","begin":true}})).await;
    let sent = t.call("ask", json!({"model":QWEN,"effort":"off","text":"first","files":[a["id"]],"desktopDraft":"new"})).await;
    let chat = sent["chat"]["id"].as_str().unwrap();
    t.done(chat).await;
    t.app.close().await;
    t.app = open(t.folder.path(), &t.world, &t.events);
    assert_eq!(t.call("recover_drafts", json!({"desktop":true})).await["files"], json!({(chat): [b]}));
    t.call("set", json!({"key":"instructions","value":"more ".repeat(100_000)})).await;
    t.ask(Some(chat), QWEN, "short").await;
    assert_eq!(t.done(chat).await["problem"]["code"], "instructions_long");
}
