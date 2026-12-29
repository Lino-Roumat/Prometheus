//! Real temporary Git repositories behind the simulated GitHub service.
mod common;
use common::boat::*;
use prometheus_trial::sim::git;
use serde_json::{json, Value};

async fn missing() -> (Boat, String) {
    let b = Boat::new().await;
    b.hub.now.lock().unwrap().omit_pull_url = true;
    b.write("README.md", "A change\n");
    let (m, _) = b.agree(&[send("Review")]).await;
    assert_eq!(m["steps"][0]["shown"]["problem"]["code"], "github_unconfirmed");
    b.hub.now.lock().unwrap().omit_pull_url = false;
    let branch = b.git(&["branch", "--show-current"]);
    (b, branch)
}

async fn inspect(b: &Boat) -> Value {
    b.t.call("inspect_push", json!({"id":b.project})).await
}

#[tokio::test]
async fn advanced_pr_confirms_history_without_sending_local_edits_or_reusing_approval() {
    let (b, branch) = missing().await;
    let tip = b.git(&["rev-parse","HEAD"]);
    let old = inspect(&b).await;
    assert_eq!(old["state"], "exact");
    b.hub.harbour.push("lino/boat", &branch, "Follow up", &[("flag.txt","blue\n")]);
    b.write("next.txt", "Keep this");
    assert_eq!(b.t.code("resolve_push", json!({"id":b.project,"report":old})).await, "github_changed");
    let report = inspect(&b).await;
    assert_eq!(report["state"], "advanced");
    assert_eq!(report["pull"]["contains"], true);
    assert_eq!(report["paths"], json!(["next.txt"]));
    let (m, asked) = b.agree(&[send("Review")]).await;
    assert!(asked.is_empty());
    assert_eq!(m["steps"][0]["shown"]["recovered"], true, "{m}");
    assert_eq!(m["steps"][0]["shown"]["commit"], tip);
    assert!(b.state().await["pending"].is_null());
    assert_eq!(b.read("next.txt"), "Keep this");
    assert!(b.hub.harbour.read("lino/boat", &branch, "next.txt").is_none());
    b.t.call("latest_repo", json!({"id":b.project})).await;
    let (next, asked) = b.agree(&[send("Next")]).await;
    assert_eq!(asked.len(), 1, "{next}");
    assert_eq!(asked[0]["adds"], 9);
    assert_eq!(states(&next), ["done"]);
    assert_eq!(b.written(), 1);
}

#[tokio::test]
async fn moved_missing_closed_and_merged_can_be_reviewed_and_ended_without_writes() {
    for case in ["renamed", "deleted", "closed", "merged", "rewritten"] {
        let (b, branch) = missing().await;
        let at = b.hub.harbour.at("lino/boat");
        match case {
            "renamed" => {
                git(&at, &["branch","-m",&branch,"renamed"]);
                b.hub.now.lock().unwrap().issues.last_mut().unwrap()["head"]["ref"] = json!("renamed");
            }
            "deleted" => { git(&at, &["branch","-D",&branch]); }
            "rewritten" => { git(&at, &["branch","-f",&branch,"main"]); }
            "closed" => b.hub.now.lock().unwrap().issues.last_mut().unwrap()["state"] = json!("closed"),
            _ => b.hub.merge(9),
        }
        b.write("keep.txt","mine");
        let before = b.hub.harbour.everything("lino/boat");
        let report = inspect(&b).await;
        match case {
            "renamed" => assert_eq!(report["other"], json!(["renamed"]), "{report}"),
            "deleted" => assert_eq!(report["state"], "missing", "{report}"),
            "rewritten" => assert_eq!(report["state"], "different"),
            _ => assert_eq!(report["pull"]["state"], case),
        }
        assert_eq!(b.state().await["pending"]["number"], 9);
        b.t.call("resolve_push", json!({"id":b.project,"report":report})).await;
        assert!(b.state().await["pending"].is_null());
        assert_eq!(b.hub.harbour.everything("lino/boat"), before);
        assert_eq!(b.read("keep.txt"), "mine");
        assert_eq!(b.written(), 1);
    }
}

#[tokio::test]
async fn lost_push_reply_needs_a_new_yes_for_the_pr_and_never_repushes() {
    let b = Boat::new().await;
    b.hub.now.lock().unwrap().lose_push_response = true;
    b.write("keep.txt","mine");
    let (m, _) = b.agree(&[send("Review")]).await;
    assert_eq!(states(&m), ["failed"]);
    let before = b.hub.harbour.everything("lino/boat");
    b.hub.now.lock().unwrap().no_more_questions = true;
    assert!(b.t.try_call("inspect_push", json!({"id":b.project})).await.is_err());
    b.hub.now.lock().unwrap().no_more_questions = false;
    assert_eq!(inspect(&b).await["state"], "exact");
    let chat = b.begin(&[send("Review")]).await;
    let m = b.t.until(&chat, |m, busy| !busy || asking(m).is_some()).await;
    let step = asking(&m).expect("a new approval");
    b.t.call("reply", json!({"id":step["id"],"yes":false})).await;
    assert_eq!(states(&b.t.done(&chat).await), ["refused"]);
    assert_eq!(b.written(), 0);
    assert_eq!(b.read("keep.txt"), "mine");
    let (retry, asked) = b.agree(&[send("Try again")]).await;
    assert_eq!(asked.len(), 1);
    assert_eq!(states(&retry), ["done"], "{retry}");
    assert_eq!(b.hub.harbour.everything("lino/boat"), before);
    assert_eq!(b.written(), 1);
}
