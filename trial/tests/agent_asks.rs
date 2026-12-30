//! What a model that works in a folder asks before it does it.

mod common;
use common::game::asking;
use common::work::*;
use serde_json::json;
use std::fs;
use std::path::Path;

#[tokio::test]
async fn deleting_asks_only_for_what_was_there_before() {
    let w = Work::new(&[("old.txt", "old"), ("keep.txt", "keep")]).await;
    let id = w
        .begin(&[
            ("write_file", json!({ "path": "new.txt", "text": "new" })),
            ("delete", json!({ "path": "new.txt" })),
            ("delete", json!({ "path": "old.txt" })),
            ("delete", json!({ "path": "keep.txt" })),
        ])
        .await;
    assert_eq!(w.reply(&id, true, "").await, json!({ "what": "delete", "path": "old.txt", "folder": false, "undo": true, "secret": false }));
    w.t.until(&id, |m, _| asking(m).is_some_and(|s| s["shown"]["path"] == "keep.txt")).await;
    w.reply(&id, false, "I still need that one").await;
    let m = w.t.done(&id).await;
    assert_eq!(states(&m), ["done", "done", "done", "refused"]);
    assert!(m["body"].as_str().unwrap().contains("They said: I still need that one"));
    assert_eq!((w.read("old.txt"), w.read("keep.txt").as_deref()), (None, Some("keep")));
    assert_eq!(changes(&m), [("deleted", "old.txt")]);
}

#[tokio::test]
async fn an_old_creation_does_not_authorize_deleting_a_replacement_or_a_folder() {
    let w = Work::new(&[]).await;
    w.all(&[
        ("write_file", json!({ "path": "plan.txt", "text": "old" })),
        ("write_file", json!({ "path": "copy.txt", "text": "old" })),
        ("write_file", json!({ "path": "notes/a.txt", "text": "old" })),
    ]).await;
    fs::write(w.at.join("plan.txt"), "new").unwrap();
    fs::remove_file(w.at.join("copy.txt")).unwrap();
    fs::write(w.at.join("copy.txt"), "my copy").unwrap();
    fs::write(w.at.join("notes/mine.txt"), "keep").unwrap();
    for path in ["plan.txt", "copy.txt", "notes"] {
        let id = w.begin(&[("delete", json!({ "path": path }))]).await;
        let ask = w.reply(&id, false, "").await;
        assert_eq!(ask["path"], path);
        assert_eq!(ask["folder"], path == "notes");
        assert_eq!(states(&w.t.done(&id).await), ["refused"]);
    }
    assert_eq!(w.read("plan.txt").as_deref(), Some("new"));
    assert_eq!(w.read("copy.txt").as_deref(), Some("my copy"));
    assert_eq!(w.read("notes/mine.txt").as_deref(), Some("keep"));
}

#[tokio::test]
async fn changes_during_the_answer_are_not_the_models_to_delete() {
    let w = Work::new(&[("pause.txt", "keep")]).await;
    let id = w.begin(&[
        ("write_file", json!({ "path": "plan.txt", "text": "old" })),
        ("delete", json!({ "path": "pause.txt" })),
        ("delete", json!({ "path": "plan.txt" })),
        ("delete", json!({ "path": "mine.txt" })),
    ]).await;
    w.t.until(&id, |m, _| asking(m).is_some()).await;
    fs::write(w.at.join("plan.txt"), "new").unwrap();
    fs::write(w.at.join("mine.txt"), "keep").unwrap();
    assert_eq!(w.reply(&id, false, "").await["path"], "pause.txt");
    for name in ["plan.txt", "mine.txt"] {
        let ask = w.reply(&id, false, "").await;
        assert_eq!(ask["path"], name);
        assert_eq!(ask["undo"], false);
    }
    assert_eq!(states(&w.t.done(&id).await), ["done", "refused", "refused", "refused"]);
    assert_eq!(w.read("plan.txt").as_deref(), Some("new"));
    assert_eq!(w.read("mine.txt").as_deref(), Some("keep"));
}

#[tokio::test]
async fn agreeing_to_delete_an_edited_file_keeps_the_persons_version_for_undo() {
    let w = Work::new(&[]).await;
    w.all(&[("write_file", json!({ "path": "plan.txt", "text": "first" }))]).await;
    fs::write(w.at.join("plan.txt"), "my revision").unwrap();
    let id = w.begin(&[("delete", json!({ "path": "plan.txt" }))]).await;
    assert_eq!(w.reply(&id, true, "").await["undo"], true);
    let m = w.t.done(&id).await;
    assert_eq!(states(&m), ["done"]);
    assert_eq!(w.read("plan.txt"), None);
    let undone = w.t.call("undo_changes", json!({ "id": m["id"], "edited": "ask" })).await;
    assert_eq!(undone["is"], "done");
    assert_eq!(w.read("plan.txt").as_deref(), Some("my revision"));
}

#[tokio::test]
async fn confirming_a_file_does_not_confirm_a_new_folder() {
    let w = Work::new(&[("plan", "old")]).await;
    let id = w.begin(&[("delete", json!({ "path": "plan" }))]).await;
    w.t.until(&id, |m, _| asking(m).is_some()).await;
    fs::remove_file(w.at.join("plan")).unwrap();
    fs::create_dir(w.at.join("plan")).unwrap();
    fs::write(w.at.join("plan/keep.txt"), "mine").unwrap();
    w.reply(&id, true, "").await;
    assert_eq!(states(&w.t.done(&id).await), ["failed"]);
    assert_eq!(w.read("plan/keep.txt").as_deref(), Some("mine"));
}

#[cfg(unix)]
#[tokio::test]
async fn a_folder_that_becomes_a_link_while_it_asks_is_left_alone() {
    let w = Work::new(&[("src/old.txt", "old"), (".env", "A=1")]).await;
    let theirs = w.at.parent().unwrap().join("theirs");
    fs::create_dir(&theirs).unwrap();
    fs::write(theirs.join("old.txt"), "not part of the project").unwrap();
    fs::write(theirs.join(".env"), "PASSWORD=not-part-of-it").unwrap();
    let swap = |from: &str, to: &Path| {
        fs::rename(w.at.join(from), w.at.join(format!("{from}-before"))).unwrap();
        std::os::unix::fs::symlink(to, w.at.join(from)).unwrap();
    };

    let id = w.begin(&[("delete", json!({ "path": "src/old.txt" }))]).await;
    w.t.until(&id, |m, _| asking(m).is_some()).await;
    swap("src", &theirs);
    w.reply(&id, true, "").await;
    let m = w.t.done(&id).await;
    assert_eq!(states(&m), ["failed"]);
    assert_eq!(fs::read_to_string(theirs.join("old.txt")).unwrap(), "not part of the project");

    let id = w.begin(&[("read_file", json!({ "path": ".env" }))]).await;
    w.t.until(&id, |m, _| asking(m).is_some()).await;
    swap(".env", &theirs.join(".env"));
    w.reply(&id, true, "").await;
    let m = w.t.done(&id).await;
    assert_eq!(states(&m), ["failed"]);
    assert!(!m["body"].to_string().contains("not-part-of-it"));
}

#[tokio::test]
async fn passwords_and_places_outside_ask() {
    let w = Work::new(&[(".env", "TOKEN=abcdefgh12345\n")]).await;
    fs::write(w.at.parent().unwrap().join("letter.txt"), "dear").unwrap();
    let id = w
        .begin(&[
            ("read_file", json!({ "path": ".env" })),
            ("read_file", json!({ "path": ".env" })),
            ("read_file", json!({ "path": "../letter.txt" })),
            ("write_file", json!({ "path": "../letter.txt", "text": "x" })),
            ("find_text", json!({ "text": "abcdefgh" })),
        ])
        .await;
    assert_eq!(w.reply(&id, true, "").await["what"], "secret");
    // the second time it was already allowed
    let outside = w.reply(&id, true, "").await;
    assert_eq!(outside["what"], "readOutside");
    assert!(outside["path"].as_str().unwrap().ends_with("letter.txt"));
    let m = w.t.until(&id, |m, _| asking(m).is_some_and(|s| s["shown"]["ask"]["what"] == "changeOutside")).await;
    assert_eq!(asking(&m).unwrap()["shown"]["diff"], "+x\n");
    w.reply(&id, false, "").await;
    let m = w.t.done(&id).await;
    assert_eq!(states(&m), ["done", "done", "done", "refused", "done"]);
    assert!(m["body"].as_str().unwrap().contains("may hold passwords: .env"));
    assert_eq!(fs::read_to_string(w.at.parent().unwrap().join("letter.txt")).unwrap(), "dear");
}

#[tokio::test]
async fn stopping_while_it_asks_means_no() {
    let w = Work::new(&[("old.txt", "old")]).await;
    let id = w.begin(&[("write_file", json!({ "path": "b.txt", "text": "b" })), ("delete", json!({ "path": "old.txt" }))]).await;
    let m = w.t.until(&id, |m, _| asking(m).is_some()).await;
    let step = asking(&m).unwrap()["id"].clone();
    // nothing can be undone while it works
    assert_eq!(w.t.code("undo_changes", json!({ "id": m["id"], "edited": "ask" })).await, "still_answering");
    w.t.call("stop", json!({ "id": id })).await;
    let m = w.t.done(&id).await;
    assert_eq!((m["state"].as_str(), states(&m)), (Some("stopped"), vec!["done", "stopped"]));
    assert_eq!(changes(&m), [("new", "b.txt")], "what it did before can still be undone");
    assert_eq!(w.t.code("reply", json!({ "id": step, "yes": true })).await, "not_asking");
    assert!(w.read("old.txt").is_some());
}
