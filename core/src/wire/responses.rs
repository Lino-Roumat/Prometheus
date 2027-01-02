//! OpenAI's "Responses", its newer way of asking. Nothing is kept there: the whole conversation is sent each time.

use super::{http, lines, text, tools::Calls, Clock, Ended, Piece, Request, Turn};
use crate::problem::{Problem, Result};
use serde_json::{json, Value};
use std::time::Instant;

/// The least it accepts as a limit.
const SHORTEST: u32 = 16;

fn items(t: &Turn) -> Vec<Value> {
    if let Some(call) = &t.of {
        return vec![json!({ "type": "function_call_output", "call_id": call.id, "output": t.text })];
    }
    // its thinking must stand before what it led to, as it was
    if !t.calls.is_empty() && !t.sealed.is_empty() {
        return t.sealed.clone();
    }
    let mut out = vec![];
    if !t.pictures.is_empty() {
        let mut parts = vec![json!({ "type": "input_text", "text": t.text })];
        parts.extend(t.pictures.iter().map(|p| json!({ "type": "input_image", "image_url": format!("data:{};base64,{}", p.mime, p.base64) })));
        out.push(json!({ "role": t.role, "content": parts }));
    } else if t.calls.is_empty() || !t.text.is_empty() {
        out.push(json!({ "role": t.role, "content": t.text }));
    }
    out.extend(t.calls.iter().map(|c| json!({ "type": "function_call", "call_id": c.id, "name": c.name, "arguments": c.tidy_inputs().to_string() })));
    out
}

fn body(r: &Request) -> Value {
    let mut b = json!({
        "model": r.model, "input": r.turns.iter().flat_map(items).collect::<Vec<_>>(), "stream": true,
        "store": false, "include": ["reasoning.encrypted_content"],
    });
    if let Some(n) = r.max_tokens {
        b["max_output_tokens"] = json!(n.max(SHORTEST));
    }
    if !r.tools.is_empty() {
        b["tools"] = r.tools.iter().map(|t| json!({ "type": "function", "name": t.name, "description": t.about, "parameters": t.inputs, "strict": false })).collect();
        if r.no_more_tools {
            b["tool_choice"] = json!("none");
        }
    }
    match r.effort.as_deref() {
        Some("off") => {
            b["reasoning"] = json!({ "effort": "none" });
            // while they think, they refuse this
            if let Some(t) = r.temperature {
                b["temperature"] = json!(t);
            }
        }
        // the thinking itself is never shown, only what it was about
        None | Some("on") => b["reasoning"] = json!({ "summary": "auto" }),
        Some(level) => b["reasoning"] = json!({ "effort": level, "summary": "auto" }),
    }
    b
}

/// Sends the question. If the service only objects to how the model should think, asks again with less of that:
/// first without the summary, which it gives to accounts it has checked, and then without a level.
async fn send(r: &Request) -> Result<reqwest::Response> {
    let client = http::client(&r.url, None)?;
    let mut b = body(r);
    loop {
        let mut q = client.post(format!("{}/responses", r.url)).json(&b);
        if let Some(k) = &r.key {
            q = q.bearer_auth(k);
        }
        let reply = q.send().await.map_err(http::unreachable)?;
        if reply.status().is_success() {
            return Ok(reply);
        }
        let problem = http::refused(reply).await;
        let said = problem.detail.as_deref().unwrap_or("").to_lowercase();
        if problem.code != "refused" || !(said.contains("reasoning") || said.contains("summar")) {
            return Err(problem);
        }
        let fields = b.as_object_mut().expect("body is an object");
        let had_summary = fields.get_mut("reasoning").and_then(Value::as_object_mut).is_some_and(|o| o.remove("summary").is_some() && !o.is_empty());
        if !had_summary && fields.remove("reasoning").is_none() {
            return Err(problem);
        }
    }
}

pub async fn stream(r: &Request, on: &mut (dyn FnMut(Piece) + Send)) -> Result<Ended> {
    let reply = send(r).await?;
    let (mut calls, mut clock) = (Calls::default(), Clock::default());
    let mut written: Vec<Value> = vec![];
    let (mut asked, mut spoke, mut thought) = (false, false, false);
    let mut end = Value::Null;
    lines(reply, |line| {
        let Some(v) = line.strip_prefix("data:").and_then(|d| serde_json::from_str::<Value>(d.trim()).ok()) else { return Ok(false) };
        let kind = text(&v, "/type");
        // the time it thinks says nothing about how fast it writes
        if kind.ends_with(".delta") && !kind.contains("reasoning") {
            clock.heard(Instant::now());
        }
        match kind {
            "response.output_text.delta" | "response.refusal.delta" => {
                spoke = true;
                on(Piece::Text(text(&v, "/delta").into()));
            }
            "response.reasoning_summary_text.delta" | "response.reasoning_text.delta" => {
                thought = true;
                on(Piece::Thinking(text(&v, "/delta").into()));
            }
            // each part of a summary is a paragraph of its own
            "response.reasoning_summary_part.added" if thought => on(Piece::Thinking("\n\n".into())),
            "response.output_item.added" if v["item"]["type"] == "function_call" => {
                asked = true;
                calls.add(&json!({ "tool_calls": [{ "index": v["output_index"], "id": v["item"]["call_id"], "function": { "name": v["item"]["name"], "arguments": "" } }] }), on);
            }
            "response.output_item.added" if v["item"]["type"] == "message" && spoke => on(Piece::Text("\n\n".into())),
            "response.function_call_arguments.delta" => {
                calls.add(&json!({ "tool_calls": [{ "index": v["output_index"], "function": { "arguments": v["delta"] } }] }), on);
            }
            "response.output_item.done" => written.push(v["item"].clone()),
            "response.completed" | "response.incomplete" => {
                end = v["response"].clone();
                return Ok(true);
            }
            "response.failed" => {
                let code = if v["response"]["error"]["code"] == "rate_limit_exceeded" { "limit_reached" } else { "server_error" };
                return Err(Problem::new(code).detail(http::message_in(&v["response"]).unwrap_or_default()));
            }
            "error" => return Err(Problem::new("server_error").detail(http::message_in(&v).unwrap_or_default())),
            _ => {}
        }
        Ok(false)
    })
    .await?;
    let why = text(&end, "/incomplete_details/reason");
    if why == "content_filter" {
        return Err(Problem::new("filtered"));
    }
    let cut_short = end["status"] == "incomplete" || !why.is_empty();
    if asked && !cut_short {
        on(Piece::Sealed(written));
    }
    let count = |path: &str| end.pointer(path).and_then(Value::as_u64);
    Ok(Ended {
        credit_nanos: None,
        stuck: false,
        cut_short,
        during: calls.end(cut_short, on),
        read: count("/usage/input_tokens"),
        written: count("/usage/output_tokens"),
        unseen: count("/usage/output_tokens_details/reasoning_tokens").unwrap_or(0),
        writing_ms: clock.ms(),
        timing: super::ProviderTiming { cached_tokens: count("/usage/input_tokens_details/cached_tokens"), ..super::ProviderTiming::default() },
        ..Ended::default()
    })
}
