//! A model that uses the tools for Prometheus itself.

use super::game::asking;
use super::{Trial, QWEN};
use serde_json::{json, Value};

pub const FREE: &str = "openrouter::google/gemma-4-31b:free";

pub struct Inside(pub Trial);

impl Inside {
    pub async fn new() -> Inside {
        Inside(Trial::new(&["strata"]).await)
    }

    /// Lets the model use a tool in a new conversation. Returns the conversation and the step once it is over.
    pub async fn does(&self, tool: &str, inputs: Value) -> (String, Value) {
        self.does_as(QWEN, tool, inputs).await
    }

    pub async fn does_as(&self, model: &str, tool: &str, inputs: Value) -> (String, Value) {
        let chat = self.0.ask(None, model, &format!("Use: {tool} {inputs}")).await;
        let m = self.0.done(&chat).await;
        (chat, m["steps"][0].clone())
    }

    /// The same for something that asks first.
    pub async fn asks(&self, tool: &str, inputs: Value) -> (String, Value) {
        self.asks_as(QWEN, tool, inputs).await
    }

    pub async fn asks_as(&self, model: &str, tool: &str, inputs: Value) -> (String, Value) {
        let chat = self.0.ask(None, model, &format!("Use: {tool} {inputs}")).await;
        let m = self.0.until(&chat, |m, _| asking(m).is_some()).await;
        (chat, asking(&m).unwrap().clone())
    }

    pub async fn reply(&self, chat: &str, step: &Value, mut reply: Value) -> Value {
        reply["id"] = step["id"].clone();
        self.0.call("reply", reply).await;
        self.0.done(chat).await["steps"][0].clone()
    }

    pub async fn undo(&self, step: &Value) {
        self.0.call("undo_step", json!({ "id": step["id"] })).await;
    }

    pub async fn start(&self) -> Value {
        self.0.call("start", json!({})).await
    }

    pub async fn project(&self, name: &str) -> Value {
        self.0.call("save_project", json!({ "name": name })).await
    }

    pub async fn projects(&self) -> Vec<Value> {
        self.start().await["projects"].as_array().unwrap().clone()
    }

    pub async fn facts(&self) -> Vec<String> {
        let all = self.0.call("memories", json!({})).await;
        all.as_array().unwrap().iter().map(|m| m["text"].as_str().unwrap().into()).collect()
    }

    /// What the model was told after it used the tool, as the pretend one repeats it.
    pub async fn found(&self, chat: &str) -> String {
        self.0.done(chat).await["body"].as_str().unwrap().split_once("I found: ").unwrap().1.trim().into()
    }

    /// A chat with something the pretend model answered.
    pub async fn talked(&self, words: &str) -> String {
        let chat = self.0.ask(None, QWEN, words).await;
        self.0.done(&chat).await;
        chat
    }
}
