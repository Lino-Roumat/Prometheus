//! A linked GitHub project, with real local git and simulated model and server responses.

mod common;
use common::boat::*;
use common::QWEN;
use serde_json::json;

#[tokio::test]
async fn an_audit_gets_repository_tools_in_its_first_prompt() {
    let b = Boat::new().await;
    let v = b.t.call("ask", json!({"projectId": b.project, "model": QWEN, "effort": "off",
        "text": "Audit this GitHub repo. Use: list_files {} then read_file {\"path\":\"src/old.js\"} then read_github {\"number\":7,\"part\":\"checks\"}"})).await;
    let m = b.t.done(v["chat"]["id"].as_str().unwrap()).await;
    let first = &b.t.world.state.questions("strata")[0];
    assert!(first["tools"].to_string().contains("read_github"));
    let hint = first["messages"][0]["content"].as_str().unwrap();
    assert!(hint.contains("lino/boat") && hint.contains("Cite paths"));
    assert_eq!(states(&m), ["done"; 3]);
    assert_eq!(m["steps"][2]["shown"]["failed"], 1);
    assert_eq!(b.written(), 0);
    assert_eq!(b.state().await["changed"], 0);
}

#[tokio::test]
async fn no_second_prompt_after_refusal_but_a_new_message_can_retry() {
    let b = Boat::new().await;
    b.write("README.md", "Local edit\n");
    let id = b.begin(&[send("Review"), send("A renamed attempt")]).await;
    let m = b.t.until(&id, |m, _| asking(m).is_some()).await;
    b.t.call("reply", json!({"id":asking(&m).unwrap()["id"],"yes":false})).await;
    assert_eq!(states(&b.t.done(&id).await), ["refused", "refused"]);
    assert_eq!(b.written(), 0);
    assert_eq!(b.read("README.md"), "Local edit\n");
    b.t.ask(Some(&id), QWEN, r#"Use: open_pull_request {"title":"Review","about":"New approval"}"#).await;
    let retry = b.t.until(&id, |m, _| asking(m).is_some()).await;
    let pending = asking(&retry).unwrap();
    assert_eq!(pending["shown"]["ask"]["files"][0]["path"], "README.md");
    b.t.call("reply", json!({"id":pending["id"], "yes":true})).await;
    let sent = b.t.done(&id).await;
    assert_eq!(sent["steps"][0]["shown"]["url"], "https://github.com/lino/boat/pull/9");
    assert_eq!(b.written(), 1);
}

#[tokio::test]
async fn a_lost_reply_is_reconciled_without_a_second_post() {
    let b = Boat::new().await;
    b.hub.now.lock().unwrap().lose_pull_response = true;
    b.write("README.md", "New\n");
    let (m, _) = b.agree(&[send("Review")]).await;
    let s = &m["steps"][0]["shown"];
    assert_eq!(s["sent"], true, "{m}");
    assert_eq!(s["commit"], b.git(&["rev-parse", "HEAD"]));
    assert_eq!(b.written(), 1);
    b.hub.now.lock().unwrap().omit_pull_url = true;
    b.write("README.md", "Updated\n");
    let (m, _) = b.agree(&[send("More")]).await;
    assert_eq!(states(&m), ["failed"]);
    let s = &m["steps"][0]["shown"];
    assert!(s["sent"].is_null() && s["url"].is_null());
    assert_eq!(s["problem"]["code"], "github_unconfirmed");
    assert_eq!(b.written(), 1);
}

#[tokio::test]
async fn an_audit_that_only_lists_files_gets_one_reminder_and_a_warning_if_still_unread() {
    for continues in [true, false] {
        let b = Boat::new().await;
        let more = if continues { r#" when told read_file {"path":"src/old.js"}"# } else { "" };
        let v = b.t.call("ask", json!({"projectId": b.project, "model": QWEN, "effort": "off",
            "text": format!("Audit this repository. Use: list_files {{}}{more}")})).await;
        let m = b.t.done(v["chat"]["id"].as_str().unwrap()).await;
        let requests = b.t.world.state.questions("strata");
        let reminders = requests.iter().filter(|r| r["messages"].as_array().unwrap().last().unwrap()["content"]
            .as_str().is_some_and(|s| s.starts_with("Not done yet."))).count();
        assert_eq!(reminders, 1);
        if continues {
            assert_eq!(states(&m), ["done", "done"]);
            assert!(m["problem"].is_null());
        } else {
            assert_eq!(states(&m), ["done"]);
            assert_eq!(m["problem"]["code"], "github_unread");
        }
        assert_eq!(b.written(), 0);
    }
}
