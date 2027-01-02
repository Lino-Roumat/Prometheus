//! Real project files and git objects, simulated GitHub and model.
mod common;
use common::{boat::*, game::give, QWEN};
use serde_json::{json, Value};

async fn ask(b: &Boat, effort: &str, text: &str) -> Value {
    let v = b.t.call("ask", json!({"projectId": b.project, "model": QWEN, "effort": effort, "text": text})).await;
    b.t.done(v["chat"]["id"].as_str().unwrap()).await
}

#[tokio::test]
async fn evidence_requires_text_and_identifies_gaps() {
    let b = Boat::new().await;
    b.write("src/old.js", "one\ntwo\nthree\n");
    for (q, gap) in [
        ("Review this project", "No file contents"),
        (r#"Audit. Use: read_file {"path":"gone.js"}"#, "`gone.js` · read unsuccessful"),
        (r#"Audit. Use: read_file {"path":"README.md"}"#, "Only README"),
        (r#"Audit. Use: read_file {"path":"src/old.js","from_char":99}"#, "no new text"),
        (r#"Inspect. Use: read_file {"path":"src/old.js","from_line":2,"lines":1} then read_github {"number":7,"part":"changes"} then read_github {"number":7,"part":"checks"}"#, "`src/old.js` · lines 2–2 of 3"),
    ] {
        let m = ask(&b, "off", q).await;
        let body = m["body"].as_str().unwrap();
        assert!(body.contains(gap) && body.contains("No project tests run"), "{body}");
        if q.contains("checks") {
            assert!(body.contains("`src/sail.js` `-1,2 +1,2`") && body.contains("tests · failure"), "{body}");
            assert!(body.contains("existing checks only") && body.contains("1 failed"), "{body}");
        } else if !q.contains("README") {
            assert_eq!(m["problem"]["code"], "github_unread");
        }
    }
}

#[tokio::test]
async fn even_max_and_skills_cannot_change_a_folder_or_remote() {
    for (effort, request) in [("off", "Review PR #7"), ("max", "Audit this project"), ("off", "/requesting-code-review src/old.js")] {
        let b = Boat::new().await;
        b.write("src/old.js", "local work\n");
        let remote = b.hub.harbour.everything("lino/boat");
        let head = b.git(&["rev-parse", "HEAD"]);
        let diff = b.git(&["diff"]);
        let q = format!(r#"{request}. Use: read_file {{"path":"src/old.js"}} then edit_file {{"path":"src/old.js","old_text":"local work","new_text":"lost"}} + write_file {{"path":"new.js","text":"x"}} + delete {{"path":"src/old.js"}} + run {{"command":"python .skills/pdf/scripts/test.py","why":"test"}} + open_pull_request {{"title":"Send","about":"changes"}} + get_latest {{"to":"main"}} + merge_pull_request {{"number":7}} + comment_on_github {{"text":"post"}} + start_threads {{}} + change_project_file {{}}"#);
        let m = ask(&b, effort, &q).await;
        let steps = m["steps"].as_array().unwrap();
        assert_eq!(steps.iter().filter(|s| s["state"] == "failed").count(), 10, "{steps:?}");
        assert!(m["body"].as_str().unwrap().contains("Blocked `edit_file`"));
        assert!(!steps.iter().any(|s| s["tool"] == "max"));
        assert_eq!(b.read("src/old.js"), "local work\n");
        assert!(!b.at.join("new.js").exists() && !b.at.join(".skills").exists());
        assert_eq!(b.git(&["rev-parse", "HEAD"]), head);
        assert_eq!(b.git(&["diff"]), diff);
        assert_eq!(b.hub.harbour.everything("lino/boat"), remote);
        assert_eq!(b.written(), 0);
        for r in b.t.world.state.questions("strata") {
            for t in r["tools"].as_array().into_iter().flatten() {
                assert!(matches!(t["function"]["name"].as_str().unwrap(), "read_file" | "list_files" | "find_text" | "list_github" | "read_github" | "list_repositories" | "use_skill"), "{t}");
            }
        }
    }
}

#[tokio::test]
async fn a_new_edit_request_can_still_send_after_approval() {
    let b = Boat::new().await;
    let v = b.t.call("ask", json!({"projectId":b.project, "model":QWEN, "effort":"off", "text":"Audit this project"})).await;
    let id = v["chat"]["id"].as_str().unwrap();
    b.t.done(id).await;
    b.t.ask(Some(id), QWEN, r#"Now make the change. Use: write_file {"path":"new.js","text":"yes"} then open_pull_request {"title":"Change","about":"approved"}"#).await;
    let m = b.t.until(id, |m, _| asking(m).is_some()).await;
    assert_eq!(b.written(), 0);
    b.t.call("reply", json!({"id":asking(&m).unwrap()["id"],"yes":true})).await;
    assert_eq!(states(&b.t.done(id).await), ["done", "done"]);
    assert_eq!(b.written(), 1);
    assert_eq!(b.read("new.js"), "yes");
}

#[tokio::test]
async fn local_only_review_with_a_skill_cannot_write() {
    let t = common::Trial::new(&["strata"]).await;
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("notes.txt");
    std::fs::write(&path, "original\r\n").unwrap();
    let project = t.call("save_project", json!({"name":"Local"})).await;
    t.app.set_folder(project["id"].as_str().unwrap(), folder.path()).unwrap();
    let v = t.call("ask", json!({"projectId":project["id"], "model":QWEN,"effort":"off",
        "text":r#"Audit these files. Use: use_skill {"skill":"humanizer"} then read_file {"path":"notes.txt","from_char":3} then write_file {"path":"notes.txt","text":"changed"}"#})).await;
    let m = t.done(v["chat"]["id"].as_str().unwrap()).await;
    assert_eq!(states(&m), ["done", "done", "failed"]);
    assert!(m["body"].as_str().unwrap().contains("partial line, bytes 3–9"));
    assert_eq!(std::fs::read(path).unwrap(), b"original\r\n");
}

#[tokio::test]
async fn continuing_an_audit_does_not_restore_writes() {
    let b = Boat::new().await;
    let v = b.t.call("ask", json!({"projectId":b.project, "model":QWEN, "effort":"off", "text":"Audit this project"})).await;
    let id = v["chat"]["id"].as_str().unwrap();
    b.t.done(id).await;
    b.t.ask(Some(id), QWEN, "Pick up where you left off.").await;
    b.t.done(id).await;
    let requests = b.t.world.state.questions("strata");
    let q = requests.iter().find(|r| r["messages"].to_string().contains("Pick up where you left off.") && r["tools"].is_array()).unwrap();
    assert!(!q["tools"].as_array().unwrap().iter().any(|t| t["function"]["name"] == "write_file"));
}

#[tokio::test]
async fn review_survives_follow_up_questions_and_restart_until_an_edit_is_requested() {
    let mut b = Boat::new().await;
    let v = b.t.call("ask", json!({"projectId":b.project, "model":QWEN, "effort":"off", "text":"Audit this project"})).await;
    let id = v["chat"]["id"].as_str().unwrap();
    b.t.done(id).await;
    b.t.app.close().await;
    b.t.app = common::open(b.t.folder.path(), &b.t.world, &b.t.events);
    b.t.call("sources", json!({})).await;
    for follow in ["Continue with the rest of the files", "What else did you find?", "Continue in French", "Resume the interrupted task"] {
        let text = format!(r#"{follow}. Use: write_file {{"path":"new.js","text":"wrong"}}"#);
        b.t.ask(Some(id), QWEN, &text).await;
        let m = b.t.done(id).await;
        assert!(m["body"].as_str().unwrap().contains("Blocked `write_file`"), "{m}");
        assert!(!b.at.join("new.js").exists());
    }
    for q in b.t.world.state.questions("strata") {
        assert!(!q["tools"].to_string().contains("write_file"));
    }
    b.t.ask(Some(id), QWEN, r#"Go ahead with the fixes. Use: write_file {"path":"new.js","text":"requested"}"#).await;
    b.t.done(id).await;
    assert_eq!(b.read("new.js"), "requested");
}

/// The project's folder after a review and then this, whose model always tries to write a file.
async fn after_a_review(words: &str) -> (Boat, String, Value) {
    let b = Boat::new().await;
    let v = b.t.call("ask", json!({"projectId":b.project, "model":QWEN, "effort":"off", "text":"Audit this project"})).await;
    let id = v["chat"]["id"].as_str().unwrap().to_string();
    assert_eq!(v["readOnly"], true);
    b.t.done(&id).await;
    let v = b.t.ask(Some(&id), QWEN, &format!(r#"{words} Use: write_file {{"path":"new.js","text":"made"}}"#)).await;
    let m = b.t.done(&v).await;
    (b, id, m)
}

#[tokio::test]
async fn ordinary_requests_work_after_a_review() {
    for words in ["Make the button blue.", "Let’s fix the first one.", "Yes, do it.", "Ajoute un bouton.", "Fix the header but don't change the footer."] {
        let (b, id, m) = after_a_review(words).await;
        assert_eq!((states(&m), b.read("new.js").as_str()), (vec!["done"], "made"), "{words}");
        assert_eq!(b.t.chat(&id).await["readOnly"], false, "{words}");
        assert!(!m["body"].as_str().unwrap().contains("Read-only review"));
    }
    for words in ["Update me on what you found.", "Fix nothing yet, just explain.", "Commit history: what do you see?"] {
        let (b, id, m) = after_a_review(words).await;
        assert_eq!(states(&m), ["failed"], "{words}");
        assert!(!b.at.join("new.js").exists() && b.t.chat(&id).await["readOnly"] == true, "{words}");
    }
}

#[tokio::test]
async fn the_button_ends_a_review_also_for_another_try_and_in_a_branch() {
    let (mut b, id, m) = after_a_review("The header is not what I had in mind.").await;
    assert_eq!(states(&m), ["failed"]);
    let open = b.t.call("allow_changes", json!({"id":id})).await;
    assert_eq!(open["readOnly"], false);
    b.t.app.close().await;
    b.t.app = common::open(b.t.folder.path(), &b.t.world, &b.t.events);
    b.t.call("sources", json!({})).await;
    b.t.call("again", json!({"messageId":m["id"], "model":QWEN, "effort":"off"})).await;
    let m = b.t.done(&id).await;
    assert_eq!((states(&m), b.read("new.js").as_str()), (vec!["done"], "made"));
    let branch = b.t.call("branch", json!({"id":m["id"]})).await;
    assert_eq!(branch["readOnly"], false);
    // the next review keeps to itself again
    b.t.ask(Some(&id), QWEN, r#"Now review it again. Use: write_file {"path":"new.js","text":"no"}"#).await;
    assert_eq!(states(&b.t.done(&id).await), ["failed"]);
    assert_eq!((b.t.chat(&id).await["readOnly"].clone(), b.read("new.js").as_str()), (json!(true), "made"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_thread_that_did_a_review_can_do_the_job_the_person_allowed() {
    let b = Boat::new().await;
    let job = r#"The title should be larger. Use: write_file {"path":"new.js","text":"made"}"#;
    let mut main: Option<String> = None;
    for (n, job) in ["Audit this project", job].into_iter().enumerate() {
        let v = b.t.call("ask", json!({"chatId":main, "projectId":b.project, "model":QWEN, "effort":"off", "text":give(&[("Boat check", job)])})).await;
        let chat = main.insert(v["chat"]["id"].as_str().unwrap().into()).clone();
        let m = b.t.until(&chat, |m, _| asking(m).is_some()).await;
        b.t.call("reply", json!({"id":asking(&m).unwrap()["id"],"yes":true})).await;
        // the question, its answer, the results and what is said about them
        common::wait_for("the results", async || {
            let c = b.t.chat(&chat).await;
            c["messages"].as_array().unwrap().len() == 4 * (n + 1) && c["running"].is_null()
        }).await;
        assert_eq!(b.at.join("new.js").exists(), n == 1);
    }
    assert_eq!(b.read("new.js"), "made");
    assert_eq!(b.t.chat(&main.unwrap()).await["readOnly"], false);
}

/// Whatever the person chose about conversations: only they let one that looks around change things.
#[tokio::test(flavor = "multi_thread")]
async fn a_thread_that_did_a_review_asks_before_it_changes_things() {
    let b = Boat::new().await;
    b.t.call("set", json!({"key":"askFirst", "value":"never"})).await;
    let mut main: Option<String> = None;
    for (n, job) in ["Audit this project", "Audit this project again"].into_iter().enumerate() {
        let v = b.t.call("ask", json!({"chatId":main, "projectId":b.project, "model":QWEN, "effort":"off", "text":give(&[("Boat check", job)])})).await;
        let chat = main.insert(v["chat"]["id"].as_str().unwrap().into()).clone();
        common::wait_for("the results", async || {
            let c = b.t.chat(&chat).await;
            c["messages"].as_array().unwrap().len() == 4 * (n + 1) && c["running"].is_null()
        }).await;
    }
    let job = r#"The title should be larger. Use: write_file {"path":"new.js","text":"made"}"#;
    b.t.call("ask", json!({"chatId":main, "projectId":b.project, "model":QWEN, "effort":"off", "text":give(&[("Boat check", job)])})).await;
    let main = main.unwrap();
    let m = b.t.until(&main, |m, _| asking(m).is_some()).await;
    b.t.call("reply", json!({"id":asking(&m).unwrap()["id"],"yes":false})).await;
    b.t.done(&main).await;
    assert!(!b.at.join("new.js").exists());
}

#[tokio::test]
async fn a_listing_reports_the_gap_without_forcing_another_pass() {
    let b = Boat::new().await;
    let m = ask(&b, "off", r#"Audit this project. Use: list_files {} when told read_file {"path":"src/old.js"}"#).await;
    assert_eq!(states(&m), ["done"], "{m}");
    assert_eq!(m["steps"][0]["tool"], "list_files");
    assert_eq!(m["problem"]["code"], "github_unread");
}
