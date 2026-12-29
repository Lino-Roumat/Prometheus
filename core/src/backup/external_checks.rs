use super::*;
use crate::backup::{copies, daily, open_or_restore, Checked, KEEP};
use crate::store::Store;

#[test]
fn fresh_profile_recovers_only_the_external_file_after_the_original_profile_is_gone() {
    let source = tempfile::tempdir().unwrap();
    let data = source.path();
    let drive = tempfile::tempdir().unwrap();
    let local = data.join("copies");
    let file = data.join("prometheus.db");
    let live = Store::open(&file).unwrap();
    live.set_setting("seen:draft:new", &json!({"words":"still typing"})).unwrap();
    live.set_setting("memory", &json!(false)).unwrap();
    rusqlite::Connection::open(&file).unwrap().execute_batch("
        INSERT INTO projects(id,name,icon,colour,created_at,updated_at) VALUES('p','Boat','cube','green',1,1);
        INSERT INTO chats(id,title,effort,head,project_id,created_at,updated_at) VALUES('c','Journey','off','a','p',1,1);
        INSERT INTO messages(id,chat_id,role,body,state,created_at) VALUES('a','c','user','Keep this','done',1);
        INSERT INTO files(id,name,kind,mime,text,size) VALUES('f','log.txt','text','text/plain','current',7);
        INSERT INTO project_files VALUES('p','f',1);
        INSERT INTO file_versions VALUES('v','f','a',2,'earlier');
        INSERT INTO file_kept VALUES('f','zoom','2');
    ").unwrap();
    daily(&live, &local, "2026-03-16").unwrap();
    let worker = External::new(data);
    let d = Destination::choose(data, drive.path()).unwrap();
    worker.store(Some(&d)).unwrap();
    let original = copies(&local).pop().unwrap();
    worker.send(&original).unwrap();
    let saved = copies(&d.folder).pop().unwrap();
    let bytes = fs::read(&saved).unwrap();
    assert_eq!(fs::read(&original).unwrap(), bytes);
    drop(live);
    let old = data.to_owned();
    source.close().unwrap();
    assert!(!old.exists());

    let fresh = tempfile::tempdir().unwrap();
    let local = fresh.path().join("copies");
    fs::create_dir(&local).unwrap();
    fs::copy(&saved, local.join(saved.file_name().unwrap())).unwrap();
    let file = fresh.path().join("prometheus.db");
    let (restored, notice) = open_or_restore(&file, &local).unwrap();
    assert_eq!(notice.unwrap().code, "restored");
    assert_eq!(restored.chat("c").unwrap().title, "Journey");
    assert_eq!(restored.project("p").unwrap().name, "Boat");
    assert_eq!(restored.desktop_drafts().unwrap()["words"]["new"], "still typing");
    assert_eq!(restored.setting("memory").unwrap(), Some(false.into()));
    let db = rusqlite::Connection::open(file).unwrap();
    let read = |sql| db.query_row(sql, [], |r| r.get::<_, String>(0)).unwrap();
    assert_eq!(read("SELECT body FROM messages"), "Keep this");
    assert_eq!(read("SELECT text FROM files"), "current");
    assert_eq!(read("SELECT text FROM file_versions"), "earlier");
    assert_eq!(read("SELECT value FROM file_kept"), "2");
    assert!(External::new(fresh.path()).status().unwrap().is_null());
    assert_eq!(fs::read(saved).unwrap(), bytes);
}

#[test]
fn disconnected_drive_does_not_redirect_backups_or_interrupt_rotation_and_retries_today() {
    let source = tempfile::tempdir().unwrap();
    let data = source.path();
    let local = data.join("copies");
    let live = Store::open(&data.join("prometheus.db")).unwrap();
    let drive = tempfile::tempdir().unwrap();
    let parent = drive.path().join("mounted");
    fs::create_dir(&parent).unwrap();
    let d = Destination::choose(data, &parent).unwrap();
    let worker = External::new(data);
    worker.store(Some(&d)).unwrap();
    let checked = Checked::default();
    let run = |day: &str| {
        checked.run(&live, &local, day).unwrap();
        worker.send(&local.join(format!("prometheus-{day}.db")))
    };
    run("2026-01-01").unwrap();
    let success = worker.status().unwrap()["last"].clone();
    assert!(success["time"].as_i64().unwrap() > 0);
    run("2026-01-01").unwrap();
    assert_eq!(worker.status().unwrap()["last"], success);
    let offline = drive.path().join("offline");
    fs::rename(&parent, &offline).unwrap();
    assert!(run("2026-01-02").is_err());
    assert!(!parent.exists());
    fs::create_dir(&parent).unwrap();
    for n in 3..=9 { assert!(run(&format!("2026-01-0{n}")).is_err()); }
    assert_eq!(fs::read_dir(&parent).unwrap().count(), 0);
    assert_eq!(copies(&local).len(), KEEP);
    assert_eq!(checked.day(&local).as_deref(), Some("2026-01-09"));
    let status = External::new(data).status().unwrap();
    assert_eq!(status["last"], success);
    assert_eq!(status["failed"], true);
    fs::remove_dir(&parent).unwrap();
    fs::rename(offline, parent).unwrap();
    run("2026-01-09").unwrap();
    assert_eq!(worker.status().unwrap()["failed"], false);
    assert_eq!(copies(&d.folder).len(), 2);
    assert_eq!(worker.status().unwrap()["last"]["name"], "prometheus-2026-01-09.db");
}

#[test]
fn full_disk_bad_readback_and_invalid_database_leave_no_partial_copy_or_false_success() {
    let source = tempfile::tempdir().unwrap();
    let data = source.path();
    let local = data.join("copies");
    let live = Store::open(&data.join("prometheus.db")).unwrap();
    let drive = tempfile::tempdir().unwrap();
    let mut d = Destination::choose(data, drive.path()).unwrap();
    for n in 1..=9 {
        daily(&live, &local, &format!("2026-05-0{n}")).unwrap();
        let latest = copies(&local).pop().unwrap();
        assert!(d.save(data, &latest, |_, out| {
            out.write_all(b"partial")?;
            Err(std::io::Error::from(std::io::ErrorKind::StorageFull).into())
        }).is_err());
    }
    assert_eq!(copies(&local).len(), KEEP);
    let latest = copies(&local).pop().unwrap();
    Store::verify(&latest).unwrap();
    assert!(d.save(data, &latest, |p, out| {
        transfer(p, out)?;
        Ok([0; 32])
    }).is_err());
    let bad = local.join("prometheus-bad.db");
    fs::write(&bad, b"broken").unwrap();
    assert!(d.save(data, &bad, |p, out| transfer(p, out)).is_err());
    assert!(d.last.is_none());
    assert_eq!(fs::read_dir(&d.folder).unwrap().count(), 1); // identity only
    let conflict = d.folder.join(latest.file_name().unwrap());
    fs::write(&conflict, b"keep").unwrap();
    assert!(d.save(data, &latest, |p, out| transfer(p, out)).is_err());
    assert_eq!(fs::read(&conflict).unwrap(), b"keep");
    assert!(d.last.is_none());
}

#[test]
fn reject_profile_paths_and_redirected_destinations() {
    let source = tempfile::tempdir().unwrap();
    let local = source.path().join("copies");
    fs::create_dir(&local).unwrap();
    assert!(Destination::choose(source.path(), &local).is_err());
    assert!(Destination::choose(source.path(), source.path()).is_err());
    let drive = tempfile::tempdir().unwrap();
    let d = Destination::choose(source.path(), drive.path()).unwrap();
    assert!(d.file("prometheus-../../escape.db").is_err());
    #[cfg(unix)]
    {
        fs::remove_file(d.folder.join(".destination")).unwrap();
        fs::remove_dir(&d.folder).unwrap();
        std::os::unix::fs::symlink(&local, &d.folder).unwrap();
        assert!(d.file("prometheus-2026-01-01.db").is_err());
    }
}

#[test]
fn missed_manual_survives_restart_daily_success_replacement_drive_and_name_conflict() {
    let source = tempfile::tempdir().unwrap();
    let data = source.path();
    let drive = tempfile::tempdir().unwrap();
    let local = data.join("copies");
    let live = Arc::new(Store::open(&data.join("prometheus.db")).unwrap());
    let worker = External::new(data);
    let d = Destination::choose(data, drive.path()).unwrap();
    worker.store(Some(&d)).unwrap();
    daily(&live, &local, &today()).unwrap();
    let morning = copies(&local).pop().unwrap();
    worker.send(&morning).unwrap();
    let old = worker.status().unwrap()["last"].clone();
    let away = drive.path().join("away");
    fs::rename(&d.folder, &away).unwrap();
    let report = inspect::drill(live.clone(), &local, None).unwrap();
    let name = report["copy"]["name"].as_str().unwrap();
    let path = local.join(name);
    worker.remember(&path).unwrap();
    assert!(worker.send(&path).is_err());
    let restarted = External::new(data);
    fs::create_dir(&d.folder).unwrap();
    fs::write(d.folder.join(".destination"), new_id()).unwrap();
    assert!(restarted.retry(&local, name).is_err());
    assert!(!d.folder.join(name).exists());
    fs::remove_dir_all(&d.folder).unwrap();
    fs::rename(away, &d.folder).unwrap();
    restarted.send(&morning).unwrap();
    let state = restarted.status().unwrap();
    assert_eq!(state["last"], old);
    assert_eq!(state["failed"], true);
    assert_eq!(state["missed"], json!([name]));
    daily(&live, &local, "2035-02-01").unwrap();
    restarted.send(&local.join("prometheus-2035-02-01.db")).unwrap();
    assert_eq!(restarted.status().unwrap()["failed"], true);
    let conflict = d.folder.join(name);
    fs::write(&conflict, b"keep").unwrap();
    assert!(restarted.retry(&local, name).is_err());
    assert_eq!(fs::read(&conflict).unwrap(), b"keep");
    fs::remove_file(&conflict).unwrap();
    restarted.retry(&local, name).unwrap();
    assert_eq!(fs::read(conflict).unwrap(), fs::read(path).unwrap());
    assert_eq!(restarted.status().unwrap()["failed"], false);
    assert_eq!(restarted.status().unwrap()["last"]["name"], "prometheus-2035-02-01.db");
    assert!(restarted.retry(&local, name).is_err());
}

#[test]
fn late_daily_never_displaces_newer_manual_and_fresh_profile_recovers_marker() {
    let source = tempfile::tempdir().unwrap();
    let data = source.path();
    let local = data.join("copies");
    let live = Arc::new(Store::open(&data.join("prometheus.db")).unwrap());
    let drive = tempfile::tempdir().unwrap();
    let d = Destination::choose(data, drive.path()).unwrap();
    let worker = External::new(data);
    worker.store(Some(&d)).unwrap();
    daily(&live, &local, &today()).unwrap();
    let first = copies(&local).pop().unwrap();
    let away = drive.path().join("away");
    fs::rename(&d.folder, &away).unwrap();
    assert!(worker.send(&first).is_err());
    live.set_setting("demo", &json!("Latest")).unwrap();
    fs::rename(away, &d.folder).unwrap();
    let report = inspect::drill(live.clone(), &local, None).unwrap();
    let name = report["copy"]["name"].as_str().unwrap();
    worker.remember(&local.join(name)).unwrap();
    worker.send(&local.join(name)).unwrap();
    let last = worker.status().unwrap()["last"].clone();
    assert_eq!(last["name"], name);
    assert!(last["captured"].is_number());
    let reopened = External::new(data);
    reopened.send(&first).unwrap();
    assert_eq!(reopened.status().unwrap()["last"], last);
    assert_eq!(copies(&d.folder).len(), 2);
    drop(live);
    source.close().unwrap();
    assert!(!local.exists());
    let clean = tempfile::tempdir().unwrap();
    let dir = clean.path().join("copies");
    fs::create_dir(&dir).unwrap();
    fs::copy(d.folder.join(name), dir.join(name)).unwrap();
    let (store, notice) = open_or_restore(&clean.path().join("prometheus.db"), &dir).unwrap();
    assert_eq!(notice.unwrap().code, "restored");
    assert_eq!(store.setting("demo").unwrap(), Some(json!("Latest")));
}

#[test]
fn legacy_config_keeps_the_hash_warning_and_unknown_capture_age() {
    let source = tempfile::tempdir().unwrap();
    let drive = tempfile::tempdir().unwrap();
    let worker = External::new(source.path());
    let d = Destination::choose(source.path(), drive.path()).unwrap();
    let hash = [7u8; 32];
    let legacy = json!({"folder": d.folder, "last": {"name":"prometheus-2025-01-01.db","time":42,"hash":hash},
        "failed":true,"daily":null});
    fs::write(worker.config(), legacy.to_string()).unwrap();
    let read = worker.read().unwrap().unwrap();
    assert_eq!(read.folder, d.folder);
    assert_eq!(read.last.as_ref().unwrap().hash, hash);
    assert!(read.identify().is_err());
    assert_eq!(worker.status().unwrap()["uncertain"], true);
    assert_eq!(worker.status().unwrap()["legacy"], true);
}

#[test]
fn retry_rejects_changed_local_bytes_and_a_new_destination() {
    let source = tempfile::tempdir().unwrap();
    let data = source.path();
    let drive = tempfile::tempdir().unwrap();
    let local = data.join("copies");
    let live = Arc::new(Store::open(&data.join("prometheus.db")).unwrap());
    let worker = External::new(data);
    let original = Destination::choose(data, drive.path()).unwrap();
    worker.store(Some(&original)).unwrap();
    let report = inspect::drill(live, &local, None).unwrap();
    let name = report["copy"]["name"].as_str().unwrap();
    worker.remember(&local.join(name)).unwrap();
    let bytes = fs::read(local.join(name)).unwrap();
    fs::write(local.join(name), b"changed").unwrap();
    assert!(worker.retry(&local, name).is_err());
    assert_eq!(worker.status().unwrap()["missed"], json!([name]));
    assert!(!original.folder.join(name).exists());
    fs::write(local.join(name), bytes).unwrap();
    let replacement = Destination::choose(data, drive.path()).unwrap();
    worker.store(Some(&replacement)).unwrap();
    assert!(worker.retry(&local, name).is_err());
    assert!(copies(&replacement.folder).is_empty());
}
