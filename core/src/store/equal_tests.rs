//! Projects from when they had a main chat.

use super::{Store, UPGRADES};
use rusqlite::{params, Connection};

/// A project as 1.43 kept it: the main chat gave a job to one thread, twice, and that one to another.
fn old(path: &std::path::Path) {
    let db = Connection::open(path).unwrap();
    let then = UPGRADES.iter().position(|sql| sql.contains("no main chat any more")).unwrap();
    for sql in &UPGRADES[..then] {
        db.execute_batch(sql).unwrap();
    }
    db.pragma_update(None, "user_version", then as i64).unwrap();
    db.execute_batch("INSERT INTO projects (id, name, about, instructions, icon, colour, pinned, created_at, updated_at) VALUES ('p', 'Harbour', '', '', 'boat', 'blue', 0, 1, 1), ('q', 'Forest', '', '', 'tree', 'green', 0, 1, 1)").unwrap();
    for (id, title, project, main) in [("main", "Harbour", "p", 1), ("other", "Forest", "q", 1), ("act", "Act one", "p", 0), ("scene", "Storm", "p", 0), ("mine", "Colours", "p", 0)] {
        db.execute("INSERT INTO chats (id, title, effort, created_at, updated_at, project_id, main, head) VALUES (?1, ?2, 'off', 1, 2, ?3, ?4, ?1 || ' answer')", params![id, title, project, main]).unwrap();
        db.execute("INSERT INTO words (body, chat_id, message_id) VALUES (?1, ?2, '')", [title, id]).unwrap();
        let by = ["act", "scene"].contains(&id).then_some("job");
        db.execute("INSERT INTO messages (id, chat_id, role, body, state, created_at, written_by) VALUES (?1 || ' question', ?1, 'user', 'A lantern for ' || ?1, 'done', 1, ?2)", params![id, by]).unwrap();
        db.execute("INSERT INTO messages (id, chat_id, parent_id, role, body, state, created_at) VALUES (?1 || ' answer', ?1, ?1 || ' question', 'assistant', 'Made for ' || ?1, 'done', 2)", [id]).unwrap();
        db.execute("INSERT INTO words (body, chat_id, message_id) VALUES ('A lantern for ' || ?1, ?1, ?1 || ' question')", [id]).unwrap();
    }
    // the person's own conversation got one too, which a thread could do before as well
    db.execute_batch("INSERT INTO jobs (id, main_id, thread_id, brought, created_at) VALUES ('1', 'main', 'act', 1, 1), ('2', 'act', 'scene', 1, 2), ('3', 'main', 'act', 0, 3), ('4', 'main', 'mine', 0, 4);
        INSERT INTO settings (key, value) VALUES ('seen:draft:p', '{\"words\":\"Typed before\",\"begin\":false}')").unwrap();
}

#[test]
fn a_main_chat_becomes_a_conversation_with_everything_in_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old.db");
    old(&path);
    let store = Store::open(&path).unwrap();
    let all = store.chats().unwrap();
    assert_eq!(all.len(), 5);
    for (id, project) in [("main", "p"), ("other", "q")] {
        let c = store.chat(id).unwrap();
        assert_eq!((c.title.as_str(), c.named, c.project_id.as_deref(), c.parent), ("Main chat", true, Some(project), None));
        let said: Vec<String> = store.messages(id).unwrap().into_iter().map(|m| m.body).collect();
        assert_eq!(said, [format!("A lantern for {id}"), format!("Made for {id}")]);
        // it is a conversation like any other now
        store.change_chat(id, &crate::store::ChatChange { title: Some("Plans".into()), ..Default::default() }).unwrap();
        assert_eq!(store.chat(id).unwrap().title, "Plans");
    }
    // it is found by its words and by its name, and no more by that of the project
    assert_eq!(store.search("lantern").unwrap().len(), 5);
    assert_eq!(store.search("plans").unwrap().len(), 2);
    assert!(store.search("harbour").unwrap().iter().all(|h| h.chat_id != "main"));

    // the threads stand where they stood, and one of the person's own is nobody's thread
    let above = |id: &str| { let c = store.chat(id).unwrap(); (c.parent, c.works_for) };
    assert_eq!((above("act"), above("scene")), ((Some("main".into()), Some("main".into())), (Some("act".into()), None)));
    assert_eq!(above("mine"), (None, Some("main".into())));
    assert_eq!(store.given("main", true).unwrap().len(), 2, "what was not brought yet still comes");
    assert_eq!(store.messages("act").unwrap()[0].given_by.as_deref(), Some("main"));

    // what was typed on the page of the project waits in the box that is there now
    assert_eq!(store.desktop_drafts().unwrap()["words"], serde_json::json!({ "new:p": "Typed before" }));
    drop(store);
    // and it is only done once
    assert_eq!(Store::open(&path).unwrap().chat("main").unwrap().title, "Plans");
}

#[test]
fn a_giver_that_is_deleted_leaves_no_chat_waiting_for_itself() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old.db");
    old(&path);
    let store = Store::open(&path).unwrap();
    // the thread was asked by the scene it had started, which in turn waits for nothing else
    store.db().execute_batch("UPDATE jobs SET brought = 1; INSERT INTO jobs (id, main_id, thread_id, brought, created_at) VALUES ('5', 'scene', 'main', 0, 5)").unwrap();
    assert_eq!((store.depth("main").unwrap(), store.below("scene").unwrap()), (1, vec!["main".to_string()]));
    store.delete_chat("act", None).unwrap();
    assert_eq!(store.chat("scene").unwrap().parent.as_deref(), Some("main"));
    assert_eq!(store.below("scene").unwrap(), ["main"]);
    store.delete_chat("scene", None).unwrap();
    assert!(store.below("main").unwrap().is_empty() && store.givers("main").unwrap().is_empty());
}
