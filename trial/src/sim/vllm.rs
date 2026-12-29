use super::{script, Shared};
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};

const APP: &str = "vllm";

pub fn routes(s: Shared) -> Router {
    Router::new().route("/v1/models", get(models)).route("/tokenize", post(tokenize)).route("/v1/chat/completions", post(chat)).with_state(s)
}

async fn models() -> Json<Value> {
    let one = |id: &str, parent: Value| json!({ "id": id, "object": "model", "owned_by": "vllm", "root": id, "parent": parent, "max_model_len": 32768 });
    Json(json!({ "data": [
        one("Qwen/Qwen4-32B", Value::Null), one("google/gemma-4-31b-it", Value::Null), one("meta/plain-8b", Value::Null), one("my-words", json!("Qwen/Qwen4-32B")),
    ] }))
}

/// What a question becomes in the words of the model.
fn shape(b: &Value) -> &'static str {
    let told = &b["chat_template_kwargs"];
    let effort = b["reasoning_effort"].as_str().or(told["reasoning_effort"].as_str());
    let thinks = told["enable_thinking"].as_bool().unwrap_or(effort.is_some_and(|e| e != "none"));
    let model = b["model"].as_str().unwrap();
    match effort {
        _ if model.contains("plain") => "",
        _ if !thinks => "no thinking",
        _ if model.contains("gemma") => "thinking",
        Some("low") => "a little",
        Some("xhigh" | "max") => "the most",
        _ => "a lot",
    }
}

async fn tokenize(Json(b): Json<Value>) -> Response {
    if b["reasoning_effort"].as_str().is_some_and(|e| !["none", "minimal", "low", "medium", "high", "xhigh", "max"].contains(&e)) {
        return (StatusCode::BAD_REQUEST, Json(json!({ "error": { "message": "Input should be 'none', 'minimal', 'low'" } }))).into_response();
    }
    let tokens: Vec<u32> = shape(&b).chars().map(|c| c as u32).collect();
    Json(json!({ "count": tokens.len(), "max_model_len": 32768, "tokens": tokens })).into_response()
}

async fn chat(State(s): State<Shared>, Json(b): Json<Value>) -> Response {
    let thinks = !matches!(shape(&b), "" | "no thinking");
    script::reply(&s, APP, b, thinks, script::openai)
}
