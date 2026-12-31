use super::*;
use std::fs::File;
use std::path::Path;
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};

async fn restored(d: &Dock) -> Trial {
    let path = d.t.folder.path().join("work.zip");
    d.t.app.export(&path).await.unwrap();
    let mut t = Trial::new(&["strata"]).await;
    assert!(t.app.import_export(&path).await.unwrap());
    t.app.close().await;
    t.app = open(t.folder.path(), &t.world, &t.events);
    assert!(!t.app.import_export(&path).await.unwrap());
    t
}

#[tokio::test(flavor = "multi_thread")]
async fn linked_crafts_keep_reads_edits_undo_and_order() {
    let d = Dock::new().await;
    let (main, _) = d.new_one(&write(PAGE)).await;
    let (other, _) = d.new_one(r#"Use: show_project_file {"name":"Harbour"}"#).await;
    d.on(&other, &change("Three", "Four")).await;
    d.on(&other, &change("Four", "Five")).await;
    let last = d.on(&other, &change("Five", "Six")).await;
    d.t.call("undo_step", json!({"id":last["steps"][0]["id"]})).await;
    assert_eq!(d.versions(&main).await.len(), 2);
    assert_eq!(d.versions(&other).await.len(), 3);
    let t = restored(&d).await;
    for id in [&other, &main] {
        assert_eq!(t.chat(id).await["versions"], json!(d.versions(id).await));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn retained_changes_survive_without_the_editing_chat_and_exclude_draft_links() {
    let d = Dock::new().await;
    let (main, made) = d.new_one(&write(PAGE)).await;
    let (other, _) = d.new_one(&change("Three", "Four")).await;
    d.t.call("delete_chat", json!({"id":other})).await;
    let id = format!("{}/0", made["id"].as_str().unwrap());
    let f = d.t.call("link_creation", json!({"id":id,"name":"Unsent","kind":"web","language":"html","content":"Draft only"})).await;
    d.t.call("save_drafts", json!({"new":{"words":"","ids":[f["id"]]}})).await;
    assert_eq!(d.versions(&main).await.len(), 1);
    let t = restored(&d).await;
    assert_eq!(t.chat(&main).await["versions"], json!(d.versions(&main).await));
    let mut archive = ZipArchive::new(File::open(d.t.folder.path().join("work.zip")).unwrap()).unwrap();
    assert!(!archive.file_names().any(|name| name.unwrap().contains("Unsent")));
    let data: Value = serde_json::from_reader(archive.by_name("everything.json").unwrap()).unwrap();
    assert!(!data.to_string().contains(f["id"].as_str().unwrap()));
}

#[tokio::test(flavor = "multi_thread")]
async fn branches_keep_their_source_and_do_not_duplicate_crafts() {
    let d = Dock::new().await;
    let (main, made) = d.new_one(&write(PAGE)).await;
    let branch = d.t.call("branch", json!({"id":made["id"]})).await;
    let id = branch["chat"]["id"].as_str().unwrap();
    let next = d.t.call("branch", json!({"id":branch["messages"][1]["id"]})).await;
    let second = next["chat"]["id"].as_str().unwrap();
    let t = restored(&d).await;
    for (chat, parent) in [(id, main.as_str()), (second, id)] {
        let copy = t.chat(chat).await;
        assert_eq!(copy["chat"]["branchOf"], parent);
        assert!(copy["messages"].as_array().unwrap().iter().all(|m| m["copied"] == true));
    }
    let all = t.call("creations", json!({"from":0})).await;
    assert_eq!(all["chats"].as_array().unwrap().len(), 1);
    assert_eq!(all["chats"][0]["chatId"], main);
    t.call("delete_chat", json!({"id":id})).await;
    assert_eq!(t.chat(second).await["messages"][1]["copied"], true);
    t.call("delete_chat", json!({"id":main})).await;
    assert_eq!(t.chat(second).await["messages"][1]["copied"], false);
}

fn rewrite(from: &Path, to: &Path, edit: impl Fn(&mut Value)) {
    let mut input = ZipArchive::new(File::open(from).unwrap()).unwrap();
    let mut output = ZipWriter::new(File::create(to).unwrap());
    for i in 0..input.len() {
        let entry = input.by_index(i).unwrap();
        if entry.name().unwrap() == "everything.json" {
            let mut data = serde_json::from_reader(entry).unwrap();
            edit(&mut data);
            output.start_file("everything.json", SimpleFileOptions::default()).unwrap();
            serde_json::to_writer(&mut output, &data).unwrap();
        } else {
            output.raw_copy_file(entry).unwrap();
        }
    }
    output.finish().unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn old_zip_recovers_recorded_edits_without_promoting_reads_or_undo() {
    let d = Dock::new().await;
    let (main, made) = d.new_one(&write(PAGE)).await;
    let (other, _) = d.new_one(r#"Use: show_project_file {"name":"Harbour"}"#).await;
    d.on(&other, &change("Three", "Four")).await;
    let last = d.on(&other, &change("Four", "Five")).await;
    d.t.call("undo_step", json!({"id":last["steps"][0]["id"]})).await;
    let branch = d.t.call("branch", json!({"id":made["id"]})).await;
    let zip = d.t.folder.path().join("today.zip");
    let old = d.t.folder.path().join("old.zip");
    d.t.app.export(&zip).await.unwrap();
    rewrite(&zip, &old, |data| {
        data.as_object_mut().unwrap().remove("copies");
        data.as_object_mut().unwrap().remove("retainedChanges");
        for content in data["contents"].as_object_mut().unwrap().values_mut() {
            content.as_object_mut().unwrap().remove("link");
        }
    });
    let t = Trial::new(&[]).await;
    assert!(t.app.import_export(&old).await.unwrap());
    let home = t.chat(&main).await;
    assert_eq!(home["versions"].as_array().unwrap().len(), 1);
    assert_eq!(home["versions"][0]["content"], PAGE.replace("Three", "Four"));
    let linked = t.chat(&other).await;
    assert_eq!(linked["versions"].as_array().unwrap().len(), 2);
    assert_eq!(linked["versions"][0]["changed"], false);
    assert_eq!(linked["versions"][1]["changed"], true);
    let imported = t.chat(branch["chat"]["id"].as_str().unwrap()).await;
    assert_eq!(imported["chat"]["branchOf"], main);
    assert_eq!(imported["messages"][1]["copied"], true);
}

#[tokio::test(flavor = "multi_thread")]
async fn references_outside_the_zip_cannot_change_existing_chats() {
    let d = Dock::new().await;
    let (_, made) = d.new_one(&write(PAGE)).await;
    d.new_one(&change("Three", "Four")).await;
    d.t.call("branch", json!({"id":made["id"]})).await;
    let zip = d.t.folder.path().join("work.zip");
    let bad = d.t.folder.path().join("bad.zip");
    d.t.app.export(&zip).await.unwrap();
    let local = Dock::new().await;
    let (chat, answer) = local.new_one(&write(PAGE)).await;
    let original = answer["id"].as_str().unwrap();
    for case in ["edit", "copy", "branch", "cycle"] {
        rewrite(&zip, &bad, |data| {
            match case {
                "edit" => {
                    for h in data["chats"].as_array_mut().unwrap() {
                        for m in h["messages"].as_array_mut().unwrap() {
                            for f in m["files"].as_array_mut().unwrap() {
                                f["link"]["creation"] = json!(format!("{original}/0"));
                            }
                        }
                    }
                }
                "copy" => *data["copies"].as_object_mut().unwrap().values_mut().next().unwrap() = json!(original),
                "branch" => data["chats"][0]["chat"]["branchOf"] = json!(chat),
                _ => data["chats"][0]["chat"]["branchOf"] = data["chats"][0]["chat"]["id"].clone(),
            }
        });
        assert!(local.t.app.import_export(&bad).await.is_err(), "{case}");
        assert_eq!(local.t.call("start", json!({})).await["chats"].as_array().unwrap().len(), 1);
        assert!(local.versions(&chat).await.is_empty());
    }
    assert!(local.t.app.import_export(&zip).await.unwrap());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_and_a_conversation_link_survive_deletion_of_the_original() {
    let d = Dock::new().await;
    let (main, _) = d.new_one(&write(PAGE)).await;
    let (other, _) = d.new_one(&change("Three", "Four")).await;
    let link = d.t.call("link_chat", json!({"id":main})).await;
    let (saved, _) = d.ask(json!({"files":[link["id"]]}), QWEN, "What is this?").await;
    d.t.call("delete_chat", json!({"id":main})).await;
    let t = restored(&d).await;
    let versions = t.chat(&other).await["versions"].clone();
    assert_eq!(versions[0]["gone"], true);
    assert_eq!(versions[0]["changed"], true);
    assert_eq!(versions[0]["content"], PAGE.replace("Three", "Four"));
    assert_eq!(t.chat(&saved).await["messages"][0]["files"][0]["link"], link["link"]);
    let text = t.call("file_words", json!({"id":link["id"]})).await;
    assert!(text.as_str().unwrap().contains("Three boats"));
}
