use super::inspect::drill;
use super::*;
use rusqlite::Connection;
use std::sync::Arc;

#[test]
fn a_clean_profile_recovers_the_active_chat_history_saved_state_and_project_files() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path();
    let dir = data.join("copies");
    let file = data.join("prometheus.db");
    let store = Arc::new(Store::open(&file).unwrap());
    let folder = data.join("outside");
    fs::create_dir(&folder).unwrap();
    let db = Connection::open(&file).unwrap();
    db.execute_batch("
        INSERT INTO projects(id,name,icon,colour,created_at,updated_at) VALUES('p','Boat','cube','green',1,1);
        INSERT INTO chats(id,title,effort,head,project_id,created_at,updated_at) VALUES('c','Trip','off','a','p',1,1);
        INSERT INTO messages(id,chat_id,role,body,state,created_at) VALUES('q','c','user','Where?','done',1);
        INSERT INTO messages(id,chat_id,parent_id,role,body,state,created_at)
            VALUES('a','c','q','assistant','North','done',2),('lost','c','q','assistant','Old answer','done',1);
        INSERT INTO files(id,name,kind,mime,text,size) VALUES('f','log.txt','text','text/plain','current',7),
            ('b742b568-2b5b-4e8d-b208-cd92c58b90c1','map.zip','text','application/zip','{}',10);
        INSERT INTO project_files SELECT 'p',id,1 FROM files;
        INSERT INTO file_versions VALUES('v','f','a',2,'earlier');
        INSERT INTO file_kept VALUES('f','zoom','2');
        INSERT INTO creations(id,chat_id) VALUES('a/0','c');
        INSERT INTO kept VALUES('a/0','page','3');
        INSERT INTO settings VALUES('memory','false');
    ").unwrap();
    db.execute("UPDATE projects SET folder=?1", [folder.to_str().unwrap()]).unwrap();
    let result = drill(store.clone(), &dir, None).unwrap();
    assert_eq!(result["copy"]["kind"], "manual");
    assert_eq!(result["messages"], 2, "current startup keeps the active line");
    assert_eq!(result["omitted"], 1);
    assert_eq!(result["versions"], 1);
    assert_eq!(result["saved"], 2);
    assert_eq!(result["included"][0]["name"], "log.txt");
    assert_eq!(result["included"][1]["extracted"], true);
    assert_eq!(result["outside"][0]["status"], "present");
    assert_eq!(result["outside"][1]["name"], "map.zip");
    assert_eq!(result["outside"][1]["status"], "missing");
    assert!(!result.to_string().contains("Where?"));
    let manual = copies(&dir).pop().unwrap();
    let before = fs::read(&manual).unwrap();
    fs::remove_dir(&folder).unwrap();
    fs::create_dir(data.join("zips")).unwrap();
    fs::write(data.join("zips/b742b568-2b5b-4e8d-b208-cd92c58b90c1.zip"), "original").unwrap();
    let again = drill(store.clone(), &dir, Some(result["copy"]["name"].as_str().unwrap().into())).unwrap();
    assert_eq!(again["outside"][0]["status"], "missing");
    assert_eq!(again["outside"][1]["status"], "present");
    assert_eq!(db.query_row("SELECT count(*) FROM messages", [], |r| r.get::<_, i64>(0)).unwrap(), 3);
    for n in 1..=4 { make(&store, &dir, &format!("2026-03-01T{n}")).unwrap(); }
    assert_eq!(before, fs::read(&manual).unwrap());
    assert_eq!(copies(&dir).len(), 3);

    let clean = tempfile::tempdir().unwrap();
    let backups = clean.path().join("copies");
    fs::create_dir(&backups).unwrap();
    fs::copy(&manual, backups.join(manual.file_name().unwrap())).unwrap();
    let restored = clean.path().join("prometheus.db");
    let (fresh, notice) = open_or_restore(&restored, &backups).unwrap();
    assert_eq!(notice.unwrap().code, "restored");
    assert_eq!(fresh.setting("memory").unwrap(), Some(false.into()));
    let db = Connection::open(&restored).unwrap();
    let read = |sql| db.query_row(sql, [], |r| r.get::<_, String>(0)).unwrap();
    assert_eq!(read("SELECT head FROM chats"), "a");
    assert_eq!(read("SELECT body FROM messages WHERE parent_id='q'"), "North");
    assert_eq!(read("SELECT text FROM files WHERE id='f'"), "current");
    assert_eq!(read("SELECT text FROM file_versions"), "earlier");
    assert_eq!(read("SELECT value FROM kept"), "3");
    assert_eq!(read("SELECT value FROM file_kept"), "2");
    assert!(!clean.path().join("zips").exists());
}

#[test]
fn a_bad_or_unknown_copy_leaves_the_profile_and_snapshots_alone() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("copies");
    fs::create_dir(&dir).unwrap();
    let live = Arc::new(Store::open(&root.path().join("prometheus.db")).unwrap());
    live.set_setting("memory", &false.into()).unwrap();
    let check = |name: &str| drill(live.clone(), &dir, Some(name.into())).unwrap_err().code;
    let bad = "prometheus-2026-01-02.db";
    fs::write(dir.join(bad), "bad").unwrap();
    assert_eq!(check(bad), "damaged");
    assert_eq!(check("../prometheus.db"), "copy_unavailable");
    assert_eq!(fs::read(dir.join(bad)).unwrap(), b"bad");
    assert_eq!(live.setting("memory").unwrap(), Some(false.into()));
    assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
}

#[test]
fn same_day_damage_is_preserved_and_replaced_only_after_verification() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("copies");
    let store = Store::open(&root.path().join("live.db")).unwrap();
    let checked = Checked::default();
    let day = "2026-03-20";
    let to = dir.join(format!("prometheus-{day}.db"));
    daily(&store, &dir, "2026-03-19").unwrap();
    let earlier = copies(&dir).pop().unwrap();
    let original = fs::read(&earlier).unwrap();
    checked.run(&store, &dir, day).unwrap();
    assert_eq!(checked.day(&dir).as_deref(), Some(day));
    assert!(!daily(&store, &dir, day).unwrap());
    store.set_setting("memory", &false.into()).unwrap();
    for bad in [&[][..], &original[..100], b"unreadable data"] {
        fs::write(&to, bad).unwrap();
        assert_eq!(checked.day(&dir), None);
        let full = make_with(&dir, day, |part| {
            fs::write(part, b"incomplete")?;
            Err(std::io::Error::from(std::io::ErrorKind::StorageFull).into())
        });
        assert!(full.is_err());
        assert!(make_with(&dir, day, |part| Ok(fs::write(part, b"broken")?)).is_err());
        assert_eq!(fs::read(&to).unwrap(), bad);
        assert_eq!(fs::read(&earlier).unwrap(), original);
        checked.run(&store, &dir, day).unwrap();
        assert_eq!(checked.day(&dir).as_deref(), Some(day));
        Store::verify(&to).unwrap();
        assert_eq!(copies(&dir).len(), 2);
        assert!(fs::read_dir(&dir).unwrap().flatten().any(|e| {
            e.file_name().to_string_lossy().starts_with("damaged-") && fs::read(e.path()).unwrap() == bad
        }));
    }
    assert_eq!(store.setting("memory").unwrap(), Some(false.into()));
    let db = Connection::open(&to).unwrap();
    assert_eq!(db.query_row("SELECT value FROM settings WHERE key='memory'", [], |r| r.get::<_, String>(0)).unwrap(), "false");
}

#[test]
fn inaccessible_or_newer_copies_are_not_replaced_and_clock_changes_keep_today() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("copies");
    let store = Store::open(&root.path().join("live.db")).unwrap();
    let day = "2026-03-10";
    let to = dir.join(format!("prometheus-{day}.db"));
    fs::create_dir_all(&to).unwrap();
    assert!(daily(&store, &dir, day).is_err());
    assert!(to.is_dir());
    fs::remove_dir(&to).unwrap();
    Connection::open(&to).unwrap().execute_batch("PRAGMA user_version=999").unwrap();
    let newer = fs::read(&to).unwrap();
    assert_eq!(daily(&store, &dir, day).unwrap_err().code, "newer_data");
    assert_eq!(fs::read(&to).unwrap(), newer);
    fs::remove_file(&to).unwrap();
    for n in 11..=17 { daily(&store, &dir, &format!("2026-03-{n}")).unwrap(); }
    assert!(daily(&store, &dir, day).unwrap());
    assert_eq!(copies(&dir).len(), KEEP);
    let original = to.metadata().unwrap().permissions();
    let mut locked = original.clone();
    locked.set_readonly(true);
    fs::set_permissions(&to, locked).unwrap();
    assert!(!daily(&store, &dir, day).unwrap());
    fs::set_permissions(&to, original).unwrap();
}

#[test]
fn a_retired_game_restores_verbatim_without_offering_the_old_skill() {
    let source = tempfile::tempdir().unwrap();
    let file = source.path().join("prometheus.db");
    let store = Store::open(&file).unwrap();
    let db = Connection::open(&file).unwrap();
    let code = "```html\n<script src='game-kit.js'></script><script>makeGame({})</script>\n```";
    db.execute_batch("
        INSERT INTO chats(id,title,effort,head,created_at,updated_at) VALUES('c','Cave','off','a',1,1);
        INSERT INTO messages(id,chat_id,role,body,state,created_at) VALUES('q','c','user','Play','done',1);
        INSERT INTO skill_uses(message_id,name,words,stays) VALUES('q','make-a-game','makeGame({})',0);
        INSERT INTO skills(id,name,about,use_when,words,maker,icon,origin,needs,alone,stays,created_at,changed_at)
            VALUES('old','make-a-game','','','makeGame({})','Prometheus','game','{\"is\":\"ready\"}','',1,0,1,1);
    ").unwrap();
    db.execute("INSERT INTO messages(id,chat_id,parent_id,role,body,state,created_at) VALUES('a','c','q','assistant',?1,'done',2)", [code]).unwrap();
    db.execute_batch("INSERT INTO creations(id,chat_id) VALUES('a/0','c'); INSERT INTO kept VALUES('a/0','gold','42');").unwrap();
    let clean = tempfile::tempdir().unwrap();
    let dir = clean.path().join("copies");
    make(&store, &dir, "2026-03-01T1").unwrap();
    let backup = copies(&dir).pop().unwrap();
    let original = fs::read(&backup).unwrap();
    let path = clean.path().join("prometheus.db");
    let (fresh, notice) = open_or_restore(&path, &dir).unwrap();
    assert_eq!(notice.unwrap().code, "restored");
    let history = fresh.messages("c").unwrap();
    assert_eq!(history[0].skill.as_ref().unwrap().words, "makeGame({})");
    assert_eq!(history[1].body, code);
    assert!(fresh.skill_named("make-a-game").unwrap().is_none());
    assert!(!fresh.skills().unwrap().iter().any(|s| s.name == "make-a-game"));
    assert_eq!(Connection::open(path).unwrap().query_row("SELECT value FROM kept", [], |r| r.get::<_, String>(0)).unwrap(), "42");
    assert_eq!(fs::read(backup).unwrap(), original);
}
