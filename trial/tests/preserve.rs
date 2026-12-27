//! A project file is only safe to replace after the whole revision was returned.
mod common;
use common::boat::*;
use serde_json::json;

#[tokio::test]
async fn partial_reads_and_targeted_changes_do_not_authorize_replacement() {
    let b = Boat::new().await;
    let write = ("write_file", json!({"path":"notes.txt","text":"replacement"}));
    for (before, read) in [
        ("hello\nimportant middle\nimportant end\n".to_string(), json!({"path":"notes.txt","lines":1})),
        ("hello".to_string(), json!({"path":"notes.txt","from_char":99})),
        ("文".repeat(90_000), json!({"path":"notes.txt"})),
    ] {
        b.write("notes.txt", &before);
        let m = b.all(&[("read_file", read), write.clone()]).await;
        assert_eq!(states(&m), ["done", "failed"]);
        assert_eq!(b.read("notes.txt"), before);
    }
    b.write("notes.txt", "hello\nimportant\n");
    let m = b.all(&[
        ("read_file", json!({"path":"notes.txt","lines":1})),
        ("edit_file", json!({"path":"notes.txt","old_text":"hello","new_text":"hello again"})),
        write.clone(),
        ("write_file", json!({"path":"notes.txt","text":"added","add":true})),
        write,
    ]).await;
    assert_eq!(states(&m), ["done", "done", "failed", "done", "failed"]);
    assert_eq!(b.read("notes.txt"), "hello again\nimportant\nadded");
}

#[tokio::test]
async fn complete_reads_in_any_order_allow_replacement_and_byte_exact_undo() {
    let b = Boat::new().await;
    let before = "\u{feff}hello\r\n\r\nimportant\r\n";
    b.write("notes.txt", before);
    let m = b.all(&[
        ("read_file", json!({"path":"notes.txt","from_line":2})),
        ("read_file", json!({"path":"notes.txt","lines":1})),
        ("write_file", json!({"path":"notes.txt","text":"updated\n"})),
    ]).await;
    assert_eq!(states(&m), ["done", "done", "done"]);
    assert_eq!(b.read("notes.txt"), "\u{feff}updated\n");
    let result = b.t.call("undo_changes", json!({"id":m["id"],"edited":"ask"})).await;
    assert_eq!(result["is"], "done");
    assert_eq!(std::fs::read(b.at.join("notes.txt")).unwrap(), before.as_bytes());
}

#[tokio::test]
async fn a_write_requested_with_the_first_read_cannot_use_its_result() {
    let b = Boat::new().await;
    b.write("notes.txt", "important");
    let request = r#"Use: read_file {"path":"notes.txt"} + write_file {"path":"notes.txt","text":"replacement"}"#;
    let v = b.t.call("ask", json!({"projectId":b.project,"text":request,"model":common::QWEN,"effort":"off"})).await;
    let m = b.t.done(v["chat"]["id"].as_str().unwrap()).await;
    assert_eq!(states(&m), ["done", "failed"]);
    assert_eq!(b.read("notes.txt"), "important");
}
