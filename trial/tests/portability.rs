mod common;
use common::{open, Trial, QWEN};
use serde_json::json;

#[tokio::test]
async fn portable_work_survives_reopen_and_a_conflict_rolls_back() {
    let source = Trial::new(&["strata"]).await;
    let project = source.call("save_project", json!({"name":"Sails","instructions":"Keep it blue"})).await;
    let p = project["id"].as_str().unwrap();
    let folder = tempfile::tempdir().unwrap();
    source.app.set_folder(p, folder.path()).unwrap();
    let f = source.call("add_file", json!({"name":"notes.pdf","text":"Portable words","mime":"application/pdf","size":70})).await;
    source.call("add_project_file", json!({"id":p,"file":f["id"]})).await;
    let sent = source.call("ask", json!({"model":QWEN,"text":"Hello","projectId":p,"effort":"off"})).await;
    let chat = sent["chat"]["id"].as_str().unwrap();
    let answer = source.done(chat).await;
    source.call("write_fact", json!({"kind":"project","projectId":p,"text":"Use cotton."})).await;
    let skill = json!({"name":"sail-plan","when":"For sails","words":"Measure twice."});
    source.call("write_skill", skill.clone()).await;
    let zip = folder.path().join("export.zip");
    source.app.export(&zip).await.unwrap();

    let mut t = Trial::new(&["strata"]).await;
    assert!(t.app.import_export(&zip).await.unwrap());
    assert!(t.app.saved_copies().to_string().contains("-manual.db"));
    t.app.close().await;
    t.app = open(t.folder.path(), &t.world, &t.events);
    assert!(!t.app.import_export(&zip).await.unwrap());
    let start = t.call("start", json!({})).await;
    assert_eq!(start["projects"].as_array().unwrap().len(), 1);
    assert_eq!(start["projects"][0]["instructions"], "Keep it blue");
    assert!(start["projects"][0]["folder"].is_null());
    assert_eq!(start["chats"].as_array().unwrap().len(), 1);
    assert_eq!(t.chat(chat).await["messages"][1]["body"], answer["body"]);
    assert_eq!(t.call("file_words", json!({"id":f["id"]})).await, "Portable words");
    assert_eq!(t.call("memories", json!({})).await[0]["text"], "Use cotton.");
    assert_eq!(start["skills"].as_array().unwrap().iter().filter(|s| s["name"]=="sail-plan" && s["on"]==false && s["stays"]==true).count(),1);

    let id = &start["skills"].as_array().unwrap().iter().find(|s| s["name"]=="sail-plan").unwrap()["id"];
    assert_eq!(t.call("skill", json!({"id":id})).await["words"],"Measure twice.");

    // The conflict is at the last stage, after inserting chats, files and memories.
    let other = Trial::new(&["strata"]).await;
    other.call("write_skill", skill).await;
    let old = other.ask(None,QWEN,"Original").await;
    other.done(&old).await;
    assert!(other.app.import_export(&zip).await.is_err());
    let current = other.call("start", json!({})).await;
    assert_eq!(current["projects"], json!([]));
    assert_eq!(current["chats"].as_array().unwrap().len(),1);
    assert_eq!(other.call("memories", json!({})).await, json!([]));
    other.ask(Some(&old),QWEN,"Still here").await;
    assert_eq!(other.done(&old).await["state"],"done");
}
