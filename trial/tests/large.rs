//! Manual synthetic benchmark. Linux with Python 3 and SQLite FTS5.
//! cargo test -p prometheus-trial --test large -- --ignored --nocapture
mod common;
use common::*;
use prometheus_core::events::Event;
use serde_json::json;
use std::time::Instant;

#[tokio::test]
#[ignore = "synthetic large profile, Linux only"]
async fn large_profile() {
    let t = Trial::new(&["ollama"]).await;
    let seed = r#"
import sqlite3,sys
db=sqlite3.connect(sys.argv[1])
with db:
 db.execute("INSERT INTO projects(id,name,icon,colour,created_at,updated_at) VALUES('p','Large','cube','green',1,1)")
 db.execute("INSERT INTO projects(id,name,icon,colour,created_at,updated_at) VALUES('files','Saved','cube','green',1,1)")
 for i in range(500):
  text=('sample project passage '+str(i)+'\n')*140
  db.execute("INSERT INTO files(id,name,kind,mime,size,text) VALUES(?,?,'text','text/plain',?,?)",(str(i),str(i)+'.txt',len(text),text))
  db.execute("INSERT INTO project_files(project_id,file_id,created_at) VALUES('p',?,?)",(str(i),i))
 for i in range(192):
  text=('synthetic craft '+str(i)+'\n').ljust(65536,'x')
  db.execute("INSERT INTO files(id,name,kind,mime,size,text) VALUES(?,?,'text','text/plain',?,?)",('k'+str(i),str(i)+'.txt',len(text),text))
  db.execute("INSERT INTO project_files(project_id,file_id,created_at) VALUES('files',?,?)",('k'+str(i),i))
  db.execute("INSERT INTO made_files(file_id,local) VALUES(?,1)",('k'+str(i),))
 db.execute("INSERT INTO chats(id,title,effort,created_at,updated_at,head) VALUES('c','Room','off',1,1,'m49999')")
 db.executemany("INSERT INTO messages(id,chat_id,parent_id,role,body,state,created_at) VALUES(?,'c',?,?,?,'done',?)",
  (('m'+str(i),'m'+str(i-1) if i else None,'assistant' if i%2 else 'user','needle '+str(i) if i<50 else 'example',i) for i in range(50000)))
 db.execute("INSERT INTO words(body,chat_id,message_id) SELECT body,chat_id,id FROM messages")
"#;
    assert!(std::process::Command::new("python3").args(["-c", seed]).arg(t.folder.path().join("prometheus.db")).status().unwrap().success());
    let rss = || std::fs::read_to_string("/proc/self/status").unwrap().lines().find(|s| s.starts_with("VmRSS:")).unwrap().to_string();
    println!("before {}", rss());
    let start = Instant::now();
    let page = t.call("creations", json!({"from":0,"summary":true})).await;
    println!("first Crafts page {:?} {} bytes {}", start.elapsed(), page.to_string().len(), rss());
    assert!(!page["files"].as_array().unwrap().is_empty());
    drop(page);
    for _ in 0..4 {
        let start = Instant::now();
        let hits = t.call("search", json!({"text":"needle","scope":{"kind":"message"}})).await;
        println!("search {:?}", start.elapsed());
        assert_eq!(hits["rows"].as_array().unwrap().len(),40);
        let start = Instant::now();
        let v = t.call("ask", json!({"model":GEMMA,"projectId":"p","text":"Which sample mentions 438?","effort":"off"})).await;
        let id = v["chat"]["id"].as_str().unwrap();
        wait_for("first word", async || t.events.lock().unwrap().iter().any(|e| matches!(e, Event::Words { chat_id, body, .. } if chat_id == id && !body.is_empty()))).await;
        println!("first word {:?} {}",start.elapsed(),rss());
        t.done(id).await;
    }
}
