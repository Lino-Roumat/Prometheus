//! Direct Messages and GenerateContent connections. Keys go in headers only.
use super::{http, lines, text, Clock, Dialect, Ended, Piece, Request, ToolCall, Turn};
use crate::problem::{Problem, Result};
use reqwest::RequestBuilder;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

fn auth(q: RequestBuilder, key: Option<&str>, claude: bool) -> Result<RequestBuilder> {
    let key = key.filter(|k| !k.is_empty()).ok_or_else(|| Problem::new("key_refused"))?;
    Ok(if claude {
        q.header("x-api-key", key).header("anthropic-version", "2023-06-01")
    } else { q.header("x-goog-api-key", key) })
}

fn valid(id: &str) -> bool {
    !id.is_empty() && id.len() <= 256 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)) && !id.starts_with('.')
}

pub(crate) async fn models(url: &str, key: Option<&str>, claude: bool) -> Result<Value> {
    let client = http::client(url, Some(Duration::from_secs(30)))?;
    let mut next = None::<String>;
    let mut all = vec![];
    for _ in 0..50 {
        let mut q = auth(client.get(format!("{url}/models")), key, claude)?;
        if let Some(token) = next.as_ref() {
            q = q.query(&[(if claude { "after_id" } else { "pageToken" }, token)]);
        }
        let v = http::read(q.send().await).await.map_err(|p| p.hide(key))?;
        let rows = v[if claude { "data" } else { "models" }].as_array().ok_or_else(|| Problem::new("not_a_model_server"))?;
        for m in rows {
            if claude {
                let id = text(m,"/id");
                if valid(id) && id.starts_with("claude-") {
                    all.push(json!({"id":id, "name":m["display_name"], "context_length":m["max_input_tokens"]}));
                }
            } else if let Some(id) = text(m,"/name").strip_prefix("models/") {
                if valid(id) && id.starts_with("gemini-") && m["supportedGenerationMethods"].as_array().is_some_and(|a| a.iter().any(|v| v=="generateContent")) {
                    all.push(json!({"id":id, "name":m["displayName"], "context_length":m["inputTokenLimit"]}));
                }
            }
        }
        next = if claude && v["has_more"] == true { v["last_id"].as_str() } else { v["nextPageToken"].as_str() }
            .filter(|s| !s.is_empty()).map(str::to_owned);
        if next.is_none() { return Ok(json!({"data":all})); }
    }
    Err(Problem::new("reply_too_big"))
}

fn parts(t: &Turn, claude: bool) -> Vec<Value> {
    if let Some(c) = &t.of {
        return vec![if claude { json!({"type":"tool_result","tool_use_id":c.id,"content":t.text}) }
            else { json!({"functionResponse":{"name":c.name,"response":{"result":t.text}}}) }];
    }
    if !claude && !t.calls.is_empty() && !t.sealed.is_empty() { return t.sealed.clone(); }
    let mut out = vec![];
    if !t.text.is_empty() {
        out.push(if claude { json!({"type":"text","text":t.text}) } else { json!({"text":t.text}) });
    }
    for p in &t.pictures {
        out.push(if claude { json!({"type":"image","source":{"type":"base64","media_type":p.mime,"data":p.base64}}) }
            else { json!({"inlineData":{"mimeType":p.mime,"data":p.base64}}) });
    }
    for c in &t.calls {
        out.push(if claude { json!({"type":"tool_use","id":c.id,"name":c.name,"input":c.tidy_inputs()}) }
            else { json!({"functionCall":{"name":c.name,"args":c.tidy_inputs()}}) });
    }
    out
}

fn body(r: &Request, claude: bool) -> Value {
    let mut turns: Vec<Value> = vec![];
    let field = if claude { "content" } else { "parts" };
    let mut b = if claude { json!({"model":r.model,"stream":true,"max_tokens":r.max_tokens.unwrap_or(4096)}) } else { json!({}) };
    for t in &r.turns {
        if t.role == "system" {
            if claude { b["system"] = json!(t.text); }
            else { b["systemInstruction"] = json!({"parts":[{"text":t.text}]}); }
            continue;
        }
        let role = match t.role { "assistant" if !claude => "model", "assistant" => "assistant", _ => "user" };
        let content = parts(t,claude);
        if content.is_empty() { continue; }
        if let Some(last) = turns.last_mut().filter(|v| v["role"] == role) {
            last[field].as_array_mut().unwrap().extend(content);
        } else { turns.push(json!({"role":role,(field):content})); }
    }
    b[if claude { "messages" } else { "contents" }] = Value::Array(turns);
    if !claude {
        if let Some(n) = r.max_tokens { b["generationConfig"]["maxOutputTokens"] = json!(n); }
    }
    if let Some(temp) = r.temperature {
        if claude { b["temperature"] = json!(temp); } else { b["generationConfig"]["temperature"] = json!(temp); }
    }
    if !r.tools.is_empty() && !r.no_more_tools {
        let schema = if claude { "input_schema" } else { "parametersJsonSchema" };
        let tools: Vec<_> = r.tools.iter().map(|t| json!({"name":t.name,"description":t.about,(schema):t.inputs})).collect();
        b["tools"] = if claude { Value::Array(tools) } else { json!([{"functionDeclarations":tools}]) };
    }
    b
}

#[derive(Default)]
struct Stream {
    end: Ended,
    clock: Clock,
    calls: Vec<ToolCall>,
    signed: Vec<Value>,
    finished: bool,
}

impl Stream {
    fn claude(&mut self, v: &Value, on: &mut dyn FnMut(Piece)) -> Result<()> {
        let block = &v["content_block"];
        let delta = &v["delta"];
        match text(v,"/type") {
            "message_start" => self.end.read = v["message"]["usage"]["input_tokens"].as_u64(),
            "content_block_start" if block["type"]=="tool_use" => {
                let name = text(block,"/name").to_owned();
                on(Piece::Calling(name.clone(),String::new()));
                self.calls.push(ToolCall { name, id:text(block,"/id").into(), inputs:String::new() });
            }
            "content_block_delta" => match text(delta,"/type") {
                "text_delta" => {
                    self.clock.heard(Instant::now());
                    on(Piece::Text(text(delta,"/text").into()));
                }
                "thinking_delta" => on(Piece::Thinking(text(delta,"/thinking").into())),
                "input_json_delta" => {
                    let c = self.calls.last_mut().ok_or_else(|| Problem::new("connection_lost"))?;
                    c.inputs.push_str(text(delta,"/partial_json"));
                    on(Piece::Calling(c.name.clone(),c.inputs.chars().take(2000).collect()));
                    on(Piece::Inputs(text(delta,"/partial_json").into()));
                }
                _ => {}
            },
            "message_delta" => {
                self.end.written = v["usage"]["output_tokens"].as_u64();
                self.end.cut_short = matches!(text(delta,"/stop_reason"),"max_tokens" | "model_context_window_exceeded");
                if delta["stop_reason"]=="refusal" { return Err(Problem::new("filtered")); }
            }
            "message_stop" => self.finished = true,
            _ => {}
        }
        Ok(())
    }

    fn gemini(&mut self, v: &Value, on: &mut dyn FnMut(Piece)) -> Result<()> {
        let c = &v["candidates"][0];
        let usage = &v["usageMetadata"];
        self.end.read = usage["promptTokenCount"].as_u64().or(self.end.read);
        self.end.unseen = usage["thoughtsTokenCount"].as_u64().unwrap_or(self.end.unseen);
        self.end.written = usage["candidatesTokenCount"].as_u64().map(|n| n.saturating_add(self.end.unseen)).or(self.end.written);
        if v["promptFeedback"]["blockReason"].is_string() { return Err(Problem::new("filtered")); }
        for part in c["content"]["parts"].as_array().into_iter().flatten() {
            if let Some(t) = part["text"].as_str().filter(|s| !s.is_empty()) {
                self.clock.heard(Instant::now());
                on(if part["thought"]==true { Piece::Thinking(t.into()) } else { Piece::Text(t.into()) });
            }
            if let Some(f) = part.get("functionCall") {
                let name = text(f,"/name").to_owned();
                let inputs = f["args"].to_string();
                on(Piece::Calling(name.clone(),inputs.chars().take(2000).collect()));
                self.calls.push(ToolCall { id:format!("gem{}", self.calls.len()), name, inputs });
            }
            // Return signed function calls intact to the same model for this answer.
            self.signed.push(part.clone());
        }
        match text(c,"/finishReason") {
            "" => return Ok(()),
            "STOP" => {}
            "MAX_TOKENS" => self.end.cut_short = true,
            _ => return Err(Problem::new("filtered")),
        }
        self.finished = true;
        Ok(())
    }
}

pub(super) async fn stream(r: &Request, on: &mut (dyn FnMut(Piece) + Send)) -> Result<Ended> {
    let claude = r.dialect == Dialect::Claude;
    if !valid(&r.model) { return Err(Problem::new("model_missing")); }
    let url = if claude { format!("{}/messages", r.url) } else { format!("{}/models/{}:streamGenerateContent?alt=sse", r.url,r.model) };
    let q = auth(http::client(&url,None)?.post(url), r.key.as_deref(), claude)?;
    let reply = q.json(&body(r,claude)).send().await.map_err(http::unreachable)?;
    if !reply.status().is_success() { return Err(http::refused(reply).await); }
    let mut s = Stream::default();
    lines(reply, |line| {
        let Some(data) = line.strip_prefix("data:") else { return Ok(false); };
        let v: Value = serde_json::from_str(data.trim()).map_err(|_| Problem::new("connection_lost"))?;
        if v.get("error").is_some() { return Err(Problem::new("server_error")); }
        if claude { s.claude(&v,on)?; } else { s.gemini(&v,on)?; }
        Ok(s.finished)
    }).await?;
    if s.end.cut_short {
        s.end.during = s.calls.first().map(|c| c.name.clone());
    } else if !s.calls.is_empty() {
        if s.calls.iter().any(|c| c.name.is_empty() || c.read_inputs().is_none()) { return Err(Problem::new("connection_lost")); }
        if !s.signed.is_empty() { on(Piece::Sealed(s.signed)); }
        for c in s.calls { on(Piece::Call(c)); }
    }
    s.end.writing_ms = s.clock.ms();
    Ok(s.end)
}
