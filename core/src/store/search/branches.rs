use super::*;
use std::time::Instant;

pub(super) fn workspace(store: &Store, chats: usize) {
    store.db().execute_batch(&format!("BEGIN;
        WITH RECURSIVE seq(i) AS (VALUES(0) UNION ALL SELECT i+1 FROM seq WHERE i+1<{chats})
        INSERT INTO chats(id,title,effort,created_at,updated_at,head)
        SELECT 'c'||i,'Room '||i,'off',i,i,'m'||(i*50+49) FROM seq;
        WITH RECURSIVE seq(i) AS (VALUES(0) UNION ALL SELECT i+1 FROM seq WHERE i+1<{messages})
        INSERT INTO messages(id,chat_id,parent_id,role,body,state,created_at)
        SELECT 'm'||i,'c'||(i/50),CASE WHEN i%50>0 THEN 'm'||(i-1) END,
            CASE WHEN i%2=0 THEN 'user' ELSE 'assistant' END,
            CASE WHEN i%50=49 THEN '~~~js'||char(10)||'common dungeon story '||i||char(10)||'~~~'
                 ELSE 'common dungeon story '||i END || CASE WHEN i=41 THEN ' RareMagicKey' ELSE '' END,'done',i FROM seq;
        INSERT INTO words (body,chat_id,message_id) SELECT title,id,'' FROM chats;
        INSERT INTO words (body,chat_id,message_id) SELECT body,chat_id,id FROM messages;
        COMMIT;", messages = chats * 50)).unwrap();
}

fn check_copy(store: &Store, chat: &str) {
    assert_eq!(store.messages(chat).unwrap().len(), 50);
    assert_eq!(store.search("RareMagicKey").unwrap().len(), 2);
    let counts = store.db().query_row("SELECT count(*), count(DISTINCT message_id) FROM words WHERE chat_id=?1", [chat],
        |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))).unwrap();
    assert_eq!(counts, (51, 51));
}

#[test]
#[ignore = "local timing run: cargo test --release -p prometheus-core large_workspace -- --ignored --nocapture"]
fn large_workspace() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("large.db");
    workspace(&Store::open(&path).unwrap(), 1000);
    let store = Store::open(&path).unwrap();
    let mut samples = [0; 6];
    for sample in &mut samples {
        let start = Instant::now();
        let id = store.branch("m49").unwrap();
        *sample = start.elapsed().as_micros();
        check_copy(&store, &id);
        store.delete_chat(&id, None).unwrap();
        assert_eq!(store.search("RareMagicKey").unwrap().len(), 1);
    }
    samples[1..].sort_unstable();
    println!("50 of 50,000 messages, first branch {} us, median of five {} us", samples[0], samples[3]);
}

#[test]
fn copied_words_survive_restart_and_restore_and_follow_edits_and_deletion() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("live.db");
    let store = Store::open(&path).unwrap();
    workspace(&store, 1);
    let chat = store.branch("m49").unwrap();
    drop(store);
    let reopened = Store::open(&path).unwrap();
    check_copy(&reopened, &chat);
    let clean = tempfile::tempdir().unwrap();
    let backups = clean.path().join("copies");
    std::fs::create_dir(&backups).unwrap();
    reopened.copy_to(&backups.join("prometheus-2026-12-29.db")).unwrap();
    drop(reopened);
    dir.close().unwrap();
    let (fresh, notice) = crate::backup::open_or_restore(&clean.path().join("restored.db"), &backups).unwrap();
    assert_eq!(notice.unwrap().code, "restored");
    check_copy(&fresh, &chat);
    let id = fresh.search("RareMagicKey").unwrap().into_iter()
        .find(|hit| hit.chat_id == chat).unwrap().message_id.unwrap();
    {
        let mut db = fresh.db();
        let tx = db.transaction().unwrap();
        tx.execute("UPDATE messages SET body='NewMagicKey' WHERE id=?1", [&id]).unwrap();
        index_message(&tx, &id).unwrap();
        index_message(&tx, &id).unwrap();
        tx.commit().unwrap();
    }
    assert_eq!(fresh.search("RareMagicKey").unwrap().len(), 1);
    assert_eq!(fresh.search("NewMagicKey").unwrap()[0].chat_id, chat);
    assert_eq!(fresh.db().query_row("SELECT count(*) FROM words WHERE message_id=?1", [&id], |r| r.get::<_, i64>(0)).unwrap(), 1);
    fresh.delete_chat(&chat, None).unwrap();
    assert!(fresh.search("NewMagicKey").unwrap().is_empty());
    assert_eq!(fresh.search("RareMagicKey").unwrap()[0].chat_id, "c0");
    assert_eq!(fresh.db().query_row("SELECT count(*) FROM words", [], |r| r.get::<_, i64>(0)).unwrap(), 51);
}

#[test]
fn failed_copy_rolls_back_both_the_title_and_the_messages() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("live.db")).unwrap();
    workspace(&store, 1);
    store.db().execute_batch("CREATE TEMP TRIGGER fail_copy BEFORE INSERT ON messages
        WHEN NEW.copy_of = 'm48' BEGIN SELECT RAISE(ABORT, 'interrupted'); END;").unwrap();
    assert!(store.branch("m49").is_err());
    let db = store.db();
    for (table, count) in [("words", 51), ("chats", 1), ("messages", 50)] {
        assert_eq!(db.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get::<_, i64>(0)).unwrap(), count);
    }
}
