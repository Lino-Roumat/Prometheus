//! Going back to a backup and returning, the way the installed app does it: it closes in between.
mod common;
use common::{open, wait_for};
use prometheus_core::App;
use prometheus_trial::sim::World;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::sync::Arc;
use tokio::runtime::Runtime;

/// One run of Prometheus, from its start until it is closed. Only then nobody has the data open any more.
fn run<T>(folder: &Path, world: &World, work: impl AsyncFnOnce(&App) -> T) -> T {
    let life = Runtime::new().unwrap();
    life.block_on(async {
        let app = open(folder, world, &Arc::default());
        wait_for("the daily copy", async || call(&app, "copies", json!({"status":true})).await["checked"].is_string()).await;
        let done = work(&app).await;
        app.close().await;
        done
    })
}

async fn call(app: &App, name: &str, args: Value) -> Value {
    app.call(name, args).await.unwrap_or_else(|p| panic!("{name}: {p:?}"))
}

async fn names(app: &App) -> Vec<String> {
    let mut all: Vec<String> = call(app, "projects", json!({})).await.as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap().into()).collect();
    all.sort();
    all
}

#[test]
fn a_backup_comes_back_and_so_does_today_with_its_zips() {
    let outside = Runtime::new().unwrap();
    let world = outside.block_on(World::new(&[]));
    let folder = tempfile::tempdir().unwrap();
    let at = folder.path();

    let (copy, zip) = run(at, &world, async |app| {
        call(app, "save_project", json!({"name":"Boat"})).await;
        let copy = app.check_copy(None).await.unwrap()["copy"]["name"].as_str().unwrap().to_string();
        let late = call(app, "save_project", json!({"name":"Late"})).await;
        // a zip lies beside the saved data, and only today's knows it
        let file = call(app, "add_file", json!({"name":"map.zip", "mime":"application/zip", "size":10, "zip":{"files":[{"name":"a.txt","text":"North"}], "left":[]}})).await;
        call(app, "add_project_file", json!({"id":late["id"], "file":file["id"]})).await;
        let zip = at.join("zips").join(format!("{}.zip", file["id"].as_str().unwrap()));
        fs::create_dir_all(at.join("zips")).unwrap();
        fs::write(&zip, "original").unwrap();
        assert_eq!(app.use_copy("prometheus-2020-01-01.db".into()).await.unwrap_err().code, "copy_unavailable");
        app.use_copy(copy.clone()).await.unwrap();
        assert_eq!(names(app).await, ["Boat", "Late"], "nothing changes before the restart");
        assert!(app.call("use_copy", json!({"selected":copy})).await.is_err(), "no phone can ask for it");
        (copy, zip)
    });

    let today = run(at, &world, async |app| {
        let start = call(app, "start", json!({})).await;
        assert_eq!((start["notice"]["code"].as_str(), start["notice"]["detail"].as_str()), (Some("went_back"), Some(copy.as_str())));
        assert_eq!(names(app).await, ["Boat"]);
        assert_eq!(app.known_projects().unwrap().len(), 3, "Boat twice, and Late, which can come back");
        // deleting cleans up what lies beside the saved data
        let gone = call(app, "projects", json!({})).await[0]["id"].clone();
        call(app, "delete_project", json!({"id":gone})).await;
        assert!(zip.is_file(), "today still needs it");
        let newest = app.saved_copies()[0].clone();
        assert_eq!(newest["kind"], "back");
        let today = newest["name"].as_str().unwrap().to_string();
        app.use_copy(today.clone()).await.unwrap();
        today
    });

    run(at, &world, async |app| {
        assert_eq!(call(app, "start", json!({})).await["notice"]["detail"], json!(today));
        assert_eq!(names(app).await, ["Boat", "Late"]);
        assert!(zip.is_file());
        let left = app.saved_copies().as_array().unwrap().iter().filter(|c| c["kind"] == "back").count();
        assert_eq!(left, 2);
    });
}

#[test]
fn a_database_copy_can_restore_an_unsent_attachment() {
    let outside = Runtime::new().unwrap();
    let world = outside.block_on(World::new(&[]));
    let folder = tempfile::tempdir().unwrap();
    let file = run(folder.path(), &world, async |app| {
        let f = call(app, "add_file", json!({"name":"draft.txt","text":"Unsent","size":6,"mime":"text/plain"})).await;
        call(app, "save_drafts", json!({"new":{"words":"Later","ids":[f["id"]]}})).await;
        let copy = app.check_copy(None).await.unwrap()["copy"]["name"].as_str().unwrap().to_string();
        call(app, "save_drafts", json!({"new":{"words":"","ids":[]}})).await;
        assert_eq!(call(app, "recover_drafts", json!({"desktop":true})).await["files"], json!({}));
        app.use_copy(copy).await.unwrap();
        f
    });
    run(folder.path(), &world, async |app| {
        let restored = call(app, "recover_drafts", json!({"desktop":true})).await;
        assert_eq!(restored["files"]["new"], json!([file]));
        assert_eq!(call(app, "file_words", json!({"id":file["id"]})).await, "Unsent");
    });
}
