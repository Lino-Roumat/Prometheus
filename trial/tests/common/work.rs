//! A project with a folder, and a model that works in it.

use super::game::asking;
use super::{Trial, QWEN};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

pub struct Work {
    pub t: Trial,
    pub project: String,
    _folder: tempfile::TempDir,
    pub at: PathBuf,
}

impl Work {
    pub async fn new(files: &[(&str, &str)]) -> Work {
        let t = Trial::new(&["strata"]).await;
        let folder = tempfile::tempdir().unwrap();
        let at = folder.path().join("boat");
        fs::create_dir(&at).unwrap();
        for (path, text) in files {
            fs::create_dir_all(at.join(path).parent().unwrap()).unwrap();
            fs::write(at.join(path), text).unwrap();
        }
        let project = t.call("save_project", json!({ "name": "Boat" })).await["id"].as_str().unwrap().to_string();
        let p = t.app.set_folder(&project, &at).unwrap();
        assert!(p["folder"].as_str().unwrap().ends_with("boat"));
        Work { t, project, _folder: folder, at }
    }

    /// Lets the pretend model use these tools one after the other. Returns the chat.
    pub async fn begin(&self, steps: &[(&str, Value)]) -> String {
        let uses: Vec<String> = steps.iter().map(|(name, inputs)| format!("{name} {inputs}")).collect();
        self.say(&format!("Use: {}", uses.join(" then "))).await
    }

    pub async fn say(&self, words: &str) -> String {
        let v = self.t.call("ask", json!({ "projectId": self.project, "text": words, "model": QWEN, "effort": "off" })).await;
        v["chat"]["id"].as_str().unwrap().into()
    }

    pub async fn all(&self, steps: &[(&str, Value)]) -> Value {
        let id = self.begin(steps).await;
        self.t.done(&id).await
    }

    pub fn read(&self, path: &str) -> Option<String> {
        fs::read_to_string(self.at.join(path)).ok()
    }

    /// Waits until a step asks, answers it, and gives back what was asked.
    pub async fn reply(&self, chat: &str, yes: bool, words: &str) -> Value {
        let m = self.t.until(chat, |m, _| asking(m).is_some()).await;
        let step = asking(&m).unwrap();
        self.t.call("reply", json!({ "id": step["id"], "yes": yes, "words": words })).await;
        self.t.until(chat, |m, _| asking(m).is_none_or(|s| s["id"] != step["id"])).await;
        step["shown"]["ask"].clone()
    }
}

pub fn shell(unix: &str, windows: &str) -> String {
    if cfg!(windows) { windows } else { unix }.into()
}

pub fn states(m: &Value) -> Vec<&str> {
    m["steps"].as_array().unwrap().iter().map(|s| s["state"].as_str().unwrap()).collect()
}

pub fn changes(m: &Value) -> Vec<(&str, &str)> {
    m["changes"]["changes"].as_array().unwrap().iter().map(|c| (c["kind"].as_str().unwrap(), c["path"].as_str().unwrap())).collect()
}
