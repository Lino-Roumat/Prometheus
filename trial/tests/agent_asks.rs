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
