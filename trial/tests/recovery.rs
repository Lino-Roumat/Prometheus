//! Repository setup and restart boundaries. Only temporary folders and the simulated service.
mod common;
use common::{boat::*, open, QWEN};
use serde_json::json;
use std::fs;

#[tokio::test]
async fn retry_after_destination_could_not_be_created() {
    let (t, _) = connected().await;
    let project = t.call("save_project", json!({"name":"Boat"})).await;
    let id = project["id"].as_str().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("not-a-directory");
    fs::write(&file, "keep").unwrap();
    assert!(t.app.download_repo(id, "lino/boat", &file).await.is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), "keep");
    let retry = t.app.download_repo(id, "lino/boat", dir.path()).await.unwrap();
    assert_eq!(retry["repo"]["name"], "lino/boat");
}

#[tokio::test]
async fn restart_while_waiting_for_approval_preserves_work_without_sending() {
    let mut b = Boat::new().await;
    let id = b.begin(&[("write_file", json!({"path":"kept.txt","text":"local"})), send("Keep work")]).await;
    let pending = b.t.until(&id, |m, _| asking(m).is_some()).await;
    let original = b.t.chat(&id).await["messages"][0]["body"].clone();
    let remote = b.hub.harbour.everything("lino/boat");
    b.t.app.close().await;
    b.t.app = open(b.t.folder.path(), &b.t.world, &b.t.events);
    let restored = b.t.chat(&id).await;
    let answer = &restored["messages"][1];
    assert_eq!(answer["id"], pending["id"]);
    assert_eq!(answer["state"], "interrupted");
    assert_eq!(restored["messages"][0]["body"], original);
    assert_eq!(states(answer), ["done", "stopped"]);
    assert_eq!(b.read("kept.txt"), "local");
    assert_eq!(b.written(), 0);
    assert_eq!(b.hub.harbour.everything("lino/boat"), remote);
    b.t.call("sources", json!({})).await;
    b.t.call("connect_github", json!({})).await;
    b.hub.now.lock().unwrap().said = prometheus_trial::sim::Said::Yes;
    b.t.call("wait_github", json!({})).await;
    let retry = r#"Use: open_pull_request {"title":"Keep work","about":"Approved separately"}"#;
    for yes in [false, true] {
        b.t.ask(Some(&id), QWEN, retry).await;
        let next = b.t.until(&id, |m, running| asking(m).is_some() || !running).await;
        let step = asking(&next).expect("a new preview");
        assert_ne!(step["id"], asking(&pending).unwrap()["id"]);
        assert_eq!(step["shown"]["ask"]["files"][0]["path"], "kept.txt");
        assert_eq!(b.hub.harbour.everything("lino/boat"), remote);
        b.t.call("reply", json!({"id":step["id"],"yes":yes})).await;
        let m = b.t.done(&id).await;
        if !yes {
            assert_eq!(states(&m), ["refused"]);
            assert_eq!(b.written(), 0);
        } else {
            assert_eq!(states(&m), ["done"]);
            let branch = b.git(&["branch","--show-current"]);
            assert_eq!(b.written(), 1);
            assert_eq!(b.hub.harbour.read("lino/boat", &branch, "kept.txt").as_deref(), Some("local"));
            assert_eq!(m["steps"][0]["shown"]["commit"], b.hub.harbour.tip("lino/boat", &branch).unwrap());
            assert_eq!(m["steps"][0]["shown"]["url"], "https://github.com/lino/boat/pull/9");
        }
    }
}

#[tokio::test]
async fn same_change_already_pushed_before_local_branch_was_recorded() {
    let b = Boat::new().await;
    // Simulate the remote accepting a push before the local checkout was updated.
    let repo = "lino/boat";
    let remote = &b.hub.harbour;
    remote.push(repo, "prometheus/retry", "Retry", &[("retry.txt","saved")]);
    let commits = remote.log(repo, "--all", "%H").len();
    b.write("retry.txt","saved");
    let (answer, _) = b.agree(&[send("Retry")]).await;
    assert_eq!(answer["steps"][0]["shown"]["problem"]["code"], "github_same_tree");
    assert_eq!(b.written(), 0);
    assert_eq!(remote.log(repo, "--all", "%H").len(), commits, "an ambiguous retry should stop or reconcile");
    assert!(remote.tip(repo, "prometheus/retry-2").is_none());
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
async fn cancel_during_setup_then_retry_without_losing_another_folder_choice() {
    use std::future::{poll_fn, Future};
    use std::task::Poll;
    let (t, _) = connected().await;
    let project = t.call("save_project", json!({"name":"Boat"})).await;
    let id = project["id"].as_str().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    // Poll through the reservation, before the simulated service has answered.
    for cancel in [true, false] {
        let mut first = Box::pin(t.app.download_repo(id, "lino/boat", dir.path()));
        poll_fn(|cx| {
            assert!(first.as_mut().poll(cx).is_pending());
            Poll::Ready(())
        }).await;
        if cancel {
            t.call("stop_download", json!({"id":id})).await;
            assert_eq!(first.await.unwrap_err().code, "stopped");
            assert!(!dir.path().join("boat").exists());
        } else {
            t.app.set_folder(id, other.path()).unwrap();
            assert_eq!(first.await.unwrap_err().code, "github_changed");
            assert!(fs::canonicalize(t.app.folder_of(id).unwrap().unwrap()).unwrap() == other.path().canonicalize().unwrap());
        }
    }
    let linked = t.app.download_repo(id, "lino/boat", dir.path()).await.unwrap();
    assert_eq!(linked["repo"]["name"], "lino/boat");
    assert!(dir.path().join("boat/src/sail.js").is_file());
}

#[tokio::test]
async fn an_approval_does_not_transfer_to_a_pull_request_that_appears_later() {
    let b = Boat::new().await;
    b.write("change.txt", "work");
    let id = b.begin(&[send("Review changes")]).await;
    let pending = b.t.until(&id, |m, _| asking(m).is_some()).await;
    b.hub.now.lock().unwrap().issues.push(json!({"number":42, "title":"Elsewhere",
        "state":"open", "head":{"ref":"prometheus/review-changes"}}));
    let remote = b.hub.harbour.everything("lino/boat");
    b.t.call("reply", json!({"id":asking(&pending).unwrap()["id"],"yes":true})).await;
    let m = b.t.done(&id).await;
    assert_eq!(m["steps"][0]["shown"]["problem"]["code"], "github_changed");
    assert_eq!(b.hub.harbour.everything("lino/boat"), remote);
    assert_eq!(b.written(), 0);
    assert_eq!(b.read("change.txt"), "work");
}

#[tokio::test]
async fn setup_keeps_a_file_added_to_the_destination_during_transfer() {
    use std::future::{poll_fn, Future};
    use std::task::Poll;
    let (t, _) = connected().await;
    let project = t.call("save_project", json!({"name":"Boat"})).await;
    let id = project["id"].as_str().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("boat");
    let file = dest.join("mine.txt");
    let mut download = Box::pin(t.app.download_repo(id, "lino/boat", dir.path()));
    // Let setup choose the empty destination. Pause the caller while the worker clones.
    poll_fn(|cx| {
        assert!(download.as_mut().poll(cx).is_pending());
        if dest.exists() { Poll::Ready(()) } else { Poll::Pending }
    }).await;
    fs::write(&file, "keep").unwrap();
    assert_eq!(download.await.unwrap_err().code, "folder_taken");
    assert_eq!(fs::read_to_string(&file).unwrap(), "keep");
    assert_eq!(fs::read_dir(&dest).unwrap().count(), 1);
    assert!(t.app.folder_of(id).unwrap().is_none());
}
