use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn manual_save_during_verification_survives_and_the_mixed_folder_is_checked_again() {
    let p = with_files().await;
    let page = game("one", CHECKS, "PAGE 3: nothing happens\nPAGE 4: nothing is kept");
    let write = |path: &str, text: &str| format!("write_file {}", json!({ "path": path, "text": text }));
    let id = p.t.ask(None, QWEN, &format!("{ASKS}Use: {} when told {} then {} + {}", write("index.html", &page), edit("one", "two"), edit("two", "three"), write("more.js", "1"))).await;
    let manual = "2";
    for n in 0..2 {
        let Asked::Try { ask, kept: None, .. } = p.next().await else { panic!("no page") };
        p.answers(ask, json!({})).await;
        p.proves(proof(false, "30", "30")).await;
        if n == 1 {
            let folder = std::path::PathBuf::from(p.t.chat(&id).await["chat"]["folder"].as_str().unwrap());
            std::fs::write(folder.join("more.js"), manual).unwrap();
        }
        p.proves(proof(n == 0, "5", if n == 0 { "5" } else { "0" })).await;
    }
    // A third, distinct score must replace both earlier sets of results.
    p.proves(proof(true, "30", "20")).await;
    p.proves(proof(false, "5", "0")).await;
    let m = p.t.whole(&id).await;
    let folder = std::path::PathBuf::from(p.t.chat(&id).await["chat"]["folder"].as_str().unwrap());
    assert_eq!(std::fs::read_to_string(folder.join("index.html")).unwrap(), page);
    assert_eq!(std::fs::read_to_string(folder.join("more.js")).unwrap(), manual);
    assert_eq!(list(&m)[2..], [("cards that hurt", Some("works")), ("a purse that is kept", Some("broken"))]);
    assert!(p.told().contains("could not be fully restored"), "{}", p.told());
}
