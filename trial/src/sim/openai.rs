use super::script::{self, Line};
use super::{Shared, KEY};
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};

const APP: &str = "openai";

pub fn routes(s: Shared) -> Router {
    Router::new().route("/v1/models", get(models)).route("/v1/responses", post(responses)).route("/v1/chat/completions", post(chat)).with_state(s)
}

async fn models(h: HeaderMap) -> Response {
    if !script::has_key(&h, KEY) {
        return script::refuse_key();
    }
    let ids = ["gpt-6-sol", "gpt-6.1-sol", "gpt-4.1", "text-embedding-3-small"];
    Json(json!({ "data": ids.map(|id| json!({ "id": id, "object": "model", "owned_by": "openai" })) })).into_response()
}

fn refuse(said: &str) -> Response {
    (StatusCode::BAD_REQUEST, Json(json!({ "error": { "message": said, "type": "invalid_request_error" } }))).into_response()
}

async fn chat(State(s): State<Shared>, h: HeaderMap, Json(b): Json<Value>) -> Response {
    if !script::has_key(&h, KEY) {
        return script::refuse_key();
    }
    if b["model"] != "gpt-4.1" {
        return refuse("Function tools with reasoning_effort are not supported in /v1/chat/completions. Please use /v1/responses instead.");
    }
    script::reply(&s, APP, b, false, script::openai)
}

/// What the script reads, from what was sent.
fn messages(input: &Value) -> Vec<Value> {
    let mut out: Vec<Value> = vec![];
    for i in input.as_array().into_iter().flatten() {
        match i["type"].as_str() {
            Some("reasoning" | "message") => {}
            Some("function_call") => {
                let call = json!({ "id": i["call_id"], "function": { "name": i["name"], "arguments": i["arguments"] } });
                match out.last_mut().filter(|m| m["tool_calls"].is_array()) {
                    Some(m) => m["tool_calls"].as_array_mut().unwrap().push(call),
                    None => out.push(json!({ "role": "assistant", "content": "", "tool_calls": [call] })),
                }
            }
            Some("function_call_output") => out.push(json!({ "role": "tool", "content": i["output"] })),
            _ => out.push(i.clone()),
        }
    }
    out
}

async fn responses(State(s): State<Shared>, h: HeaderMap, Json(mut b): Json<Value>) -> Response {
    if !script::has_key(&h, KEY) {
        return script::refuse_key();
    }
    let effort = b["reasoning"]["effort"].as_str().unwrap_or("medium").to_string();
    if b["reasoning"].get("summary").is_some() && b["model"] == "gpt-6.1-sol" {
        return refuse("Your organization must be verified to generate reasoning summaries.");
    }
    if effort == "none" && b["model"] == "gpt-6.1-sol" {
        return refuse("Unsupported value: 'reasoning.effort' does not support 'none' with this model.");
    }
    if b["store"] != false {
        return refuse("The pretend service wants nothing to be kept.");
    }
    // a call that came from thinking is only taken back with it
    let input = b["input"].as_array().cloned().unwrap_or_default();
    let alone = |n: usize| n.checked_sub(1).is_none_or(|p| input[p]["type"] != "reasoning" && input[p]["type"] != "function_call");
    if effort != "none" && input.iter().enumerate().any(|(n, i)| i["type"] == "function_call" && alone(n)) {
        return refuse("Item 'fc_1' of type 'function_call' was provided without its required 'reasoning' item.");
    }
    b["messages"] = json!(messages(&b["input"]));
    script::reply(&s, APP, b, effort != "none", write)
}

fn write(l: Line) -> String {
    let event = |v: Value| format!("event: {}\ndata: {v}\n\n", v["type"].as_str().unwrap());
    match l {
        Line::Think(t) => {
            let item = json!({ "id": "rs_1", "type": "reasoning", "summary": [{ "type": "summary_text", "text": t }], "encrypted_content": "sealed" });
            event(json!({ "type": "response.reasoning_summary_text.delta", "output_index": 0, "delta": t })) + &event(json!({ "type": "response.output_item.done", "output_index": 0, "item": item }))
        }
        Line::Text(t) => event(json!({ "type": "response.output_text.delta", "output_index": 1, "delta": t })),
        Line::Call(n, name, inputs) => {
            let item = |inputs: &str| json!({ "id": format!("fc_{n}"), "type": "function_call", "call_id": format!("call{n}"), "name": name, "arguments": inputs });
            let (a, b) = inputs.split_at(inputs.len() / 2);
            let bit = |words: &str| event(json!({ "type": "response.function_call_arguments.delta", "output_index": n + 2, "delta": words }));
            event(json!({ "type": "response.output_item.added", "output_index": n + 2, "item": item("") })) + &bit(a) + &bit(b)
                + &event(json!({ "type": "response.output_item.done", "output_index": n + 2, "item": item(&inputs) }))
        }
        Line::More(n, words) => event(json!({ "type": "response.function_call_arguments.delta", "output_index": n + 2, "delta": words })),
        Line::End("length") => event(json!({ "type": "response.incomplete", "response": { "status": "incomplete", "incomplete_details": { "reason": "max_output_tokens" } } })),
        Line::End(_) => event(json!({ "type": "response.completed", "response": { "status": "completed", "usage": { "input_tokens": 90, "output_tokens": 60, "output_tokens_details": { "reasoning_tokens": 40 } } } })),
        Line::Lost => unreachable!(),
    }
}
