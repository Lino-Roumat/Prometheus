use super::*;
use crate::store::UPGRADES;
use std::time::Instant;

fn seed(db: &Connection) {
    db.execute_batch("
        INSERT INTO projects(id,name,about,instructions,icon,colour,created_at,updated_at) VALUES
          ('p','Aurora','Café sketches','hiddenprompt','cube','green',10,20),
          ('b','Other','','','cube','blue',10,40);
        INSERT INTO chats(id,title,effort,created_at,updated_at,project_id,head) VALUES
          ('c','Lighthouse','off',5,50,'p','a'), ('d','Pier','off',6,60,'p','r');
        INSERT INTO messages(id,chat_id,role,body,state,created_at,parent_id) VALUES
          ('q','c','user','Azure beacon','done',10,NULL), ('a','c','assistant','Azure ocean','done',20,'q'),
          ('r','d','user','Wind','done',30,NULL);
        INSERT INTO words SELECT title,id,'' FROM chats;
        INSERT INTO words SELECT body,chat_id,id FROM messages;
        INSERT INTO files(id,name,kind,mime,text,size) VALUES
          ('f','report.txt','text','text/plain','Café lantern',7),
          ('g','boat.txt','text','text/plain','anchor',6),
          ('u','unsent.txt','text','text/plain','unpublished',11),
          ('l','old.txt','text','text/plain','linkprivate',11);
        INSERT INTO links(file_id,chat_id,act,local,created_at) VALUES('l','d','brought',1,20);
        INSERT INTO project_files VALUES ('p','f',30);
        INSERT INTO message_files VALUES ('q','g',0),('q','l',1);
        INSERT INTO notes(id,chat_id,message_id,words,urgent,created_at,heard) VALUES
          ('n','d','a','Seashell',0,35,'r'),('pending','d','a','unheard',0,40,NULL);
        INSERT INTO settings VALUES ('hidden','true');
    ").unwrap();
}

fn find(store: &Store, text: &str, kind: &str) -> Vec<Hit> {
    store.workspace(text, Scope { kind: kind.into(), ..Scope::default() }).unwrap().rows
}

#[test]
fn filters_and_direct_targets_follow_the_current_sources() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("live.db")).unwrap();
    seed(&store.db());
    let search = |q| find(&store, q, "all");
    assert_eq!(search("cafe").len(), 2);
    assert_eq!(search("aur")[0].project_id.as_deref(), Some("p"));
    assert_eq!(search("lighthouse")[0].kind, "chat");
    assert_eq!(search("azure").len(), 1);
    assert_eq!(find(&store, "azure", "message").len(), 2);
    assert!(find(&store, "azure", "chat").is_empty());
    assert_eq!(search("anchor")[0].message_id.as_deref(), Some("q"));
    assert_eq!(search("seashell")[0].message_id.as_deref(), Some("r"));
    assert_eq!(find(&store, "report", "document")[0].id, "f");
    assert!(search("cafe lan")[0].excerpt.contains("lantern"));
    for term in ["unpublished","hidden","unheard","linkprivate","*()"] {
        assert!(search(term).is_empty(), "{term}");
    }
    store.db().execute_batch("UPDATE chats SET head=NULL").unwrap();
    for term in ["azure", "anchor", "seashell"] {
        assert!(search(term).is_empty(), "{term}");
    }
    store.db().execute_batch("UPDATE chats SET head=CASE id WHEN 'c' THEN 'a' ELSE 'r' END").unwrap();
    assert_eq!(search("seashell").len(), 1);
    let dated = |project: &str, after, before| store.workspace("cafe", Scope {
        kind: "all".into(), project_id: Some(project.into()), after: Some(after), before: Some(before),
    }).unwrap().rows;
    assert_eq!(dated("p", 20, 30)[0].kind, "project");
    assert_eq!(dated("p", 30, 31)[0].kind, "document");
    assert!(dated("b", 0, 100).is_empty());
    store.db().execute_batch("UPDATE chats SET project_id='b' WHERE id='d'").unwrap();
    assert!(search("seashell").is_empty());
    store.db().execute_batch("UPDATE chats SET project_id='p' WHERE id='d'; UPDATE notes SET heard=NULL").unwrap();
    assert!(search("seashell").is_empty());
    store.delete_chat("c", None).unwrap();
    assert!(search("anchor").is_empty());
    assert!(search("azure").is_empty());
}

#[test]
fn old_profile_migrates_and_keeps_only_live_text_through_edit_rollback_and_recovery() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old.db");
    let old = Connection::open(&path).unwrap();
    for sql in &UPGRADES[..18] { old.execute_batch(sql).unwrap(); }
    old.pragma_update(None, "user_version", 18).unwrap();
    seed(&old);
    drop(old);
    let store = Store::open(&path).unwrap();
    assert_eq!(find(&store, "lantern", "all").len(), 1);
    store.db().execute_batch("BEGIN; UPDATE files SET text='rejected' WHERE id='f'; ROLLBACK;
        UPDATE projects SET name='Sunrise' WHERE id='p'").unwrap();
    assert!(find(&store, "rejected", "all").is_empty());
    assert!(find(&store, "aurora", "all").is_empty());
    assert_eq!(find(&store, "sunrise", "all").len(), 1);
    store.rewrite_file("f", "Café lantern", "Freshwater", "a").unwrap().unwrap();
    assert!(find(&store, "lantern", "all").is_empty());
    let clean = tempfile::tempdir().unwrap();
    let backups = clean.path().join("copies");
    std::fs::create_dir(&backups).unwrap();
    // A snapshot with missing index entries must be searchable after recovery.
    store.db().execute_batch("DELETE FROM catalog; DELETE FROM words;").unwrap();
    store.copy_to(&backups.join("prometheus-2026-12-29.db")).unwrap();
    drop(store);
    dir.close().unwrap();
    let (fresh, notice) = crate::backup::open_or_restore(&clean.path().join("fresh.db"), &backups).unwrap();
    assert_eq!(notice.unwrap().code, "restored");
    assert_eq!(find(&fresh, "azure", "message").len(), 2);
    assert_eq!(find(&fresh, "freshwater", "all")[0].id, "f");
    assert_eq!(find(&fresh, "seashell", "note").len(), 1);
    fresh.remove_project_file("p","f").unwrap();
    assert!(find(&fresh, "freshwater", "all").is_empty());
}

#[test]
#[ignore = "manual timing on a generated database"]
fn measure_workspace_search() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("speed.db")).unwrap();
    super::super::branches::workspace(&store, 1000);
    for term in ["RareMagicKey", "common"] {
        let mut times = [0; 20];
        for t in &mut times {
            let start = Instant::now();
            let found = find(&store, term, "all");
            *t = start.elapsed().as_micros();
            assert_eq!(found.len(), if term == "common" { 40 } else { 1 });
        }
        times.sort_unstable();
        println!("{term} median {} us, p95 {} us", times[9], times[18]);
    }
}
