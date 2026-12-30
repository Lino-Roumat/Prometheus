//! Online services, connected with the person's own key.

use super::{efforts, known_efforts, named, vllm, Model, Place, Route};
use crate::problem::{Problem, Result};
use crate::store::Service;
use crate::wire::{http, Dialect};
use futures_util::future::join_all;
use serde::Serialize;
use serde_json::Value;
use std::time::Duration;

#[derive(Serialize)]
pub struct Preset {
    pub kind: &'static str,
    pub name: &'static str,
    pub url: &'static str,
    /// The page where the person makes a key.
    pub keys: &'static str,
}

pub const PRESETS: &[Preset] = &[
    Preset { kind: "openrouter", name: "OpenRouter", url: "https://openrouter.ai/api/v1", keys: "https://openrouter.ai/settings/keys" },
    Preset { kind: "openai", name: "OpenAI", url: "https://api.openai.com/v1", keys: "https://platform.openai.com/api-keys" },
    Preset { kind: "claude", name: "Claude", url: "https://api.anthropic.com/v1", keys: "https://platform.claude.com/settings/keys" },
    Preset { kind: "gemini", name: "Gemini", url: "https://generativelanguage.googleapis.com/v1beta", keys: "https://aistudio.google.com/apikey" },
    Preset { kind: "grok", name: "Grok", url: "https://api.x.ai/v1", keys: "https://console.x.ai" },
];

/// A server added by hand can be on this PC. The known services never are.
pub fn place(s: &Service) -> Place {
    if PRESETS.iter().any(|p| p.kind == s.kind) { Place::Cloud } else { http::place_of(&s.url) }
}

/// Everything the service offers that can hold a conversation.
pub async fn offered(s: &Service, key: Option<&str>) -> Result<Vec<Model>> {
    if s.kind == "openrouter" {
        // its model list is public, so only this tells whether the key works
        http::get(&format!("{}/key", s.url), key, Duration::from_secs(20)).await?;
    }
    let v = match s.kind.as_str() {
        "claude" | "gemini" => crate::wire::native::models(&s.url, key, s.kind == "claude").await?,
        _ => http::get(&format!("{}/models", s.url), key, Duration::from_secs(30)).await?,
    };
    let rows = v["data"].as_array().ok_or_else(|| Problem::new("not_a_model_server"))?;
    let mut out: Vec<Model> = rows.iter().filter_map(|m| describe(s, m)).collect();
    ask_vllm(s, key, rows, &mut out).await;
    out.sort_by_key(|m| m.name.to_lowercase());
    Ok(out)
}

async fn ask_vllm(s: &Service, key: Option<&str>, rows: &[Value], out: &mut [Model]) {
    let ids: Vec<&str> = rows.iter().filter(|m| vllm::runs(m)).filter(|m| std::ptr::eq(vllm::parent(m, rows), *m)).filter_map(|m| m["id"].as_str()).collect();
    let found = join_all(ids.iter().map(|id| vllm::levels(&s.url, key, id))).await;
    for m in rows.iter().filter(|m| vllm::runs(m)) {
        let known = ids.iter().zip(&found).find(|(id, _)| vllm::parent(m, rows)["id"] == **id);
        if let (Some(o), Some((_, (efforts, top)))) = (out.iter_mut().find(|o| m["id"] == o.id), known) {
            (o.efforts, o.vllm) = (efforts.clone(), true);
            o.top = top.clone().filter(|_| o.place == Place::Local);
        }
    }
}

/// What was saved when a model was chosen can be older than what is known about it now.
pub fn renewed(s: &Service, mut m: Model) -> Model {
    if s.kind != "openrouter" && !m.vllm {
        m.efforts = named::levels(&m.id);
    }
    m.place = place(s);
    m.vision = m.vision_override.unwrap_or_else(|| m.vision || (s.kind != "openrouter" && sees(&m.id)));
    m
}

fn sees(id: &str) -> bool {
    let low = id.to_lowercase();
    let bare = low.rsplit('/').next().unwrap_or_default();
    (bare == "o3" || bare.starts_with("o3-")) && !bare.starts_with("o3-mini")
        || ["claude-3", "claude-sonnet-", "claude-opus-", "claude-haiku-", "gemini-1.5", "gemini-2", "gemini-3", "pixtral", "o4-mini"]
            .iter().any(|prefix| bare.starts_with(prefix))
}

fn describe(s: &Service, m: &Value) -> Option<Model> {
    let id = m["id"].as_str()?;
    let low = id.to_lowercase();
    // services list these beside the chat models, without saying what they are
    const OTHER: &[&str] = &["embed", "whisper", "tts", "dall-e", "moderation", "transcribe", "realtime", "image", "imagine", "sora", "davinci", "babbage", "audio", "rerank", "video"];
    let has = |path: &str, what: &str| m.pointer(path).and_then(Value::as_array).map(|a| a.iter().any(|x| x == what));
    match has("/architecture/output_modalities", "text") {
        Some(false) => return None,
        None if s.kind != "openrouter" && OTHER.iter().any(|w| low.contains(w)) => return None,
        _ => {}
    }
    let zero = |p: &str| m.pointer(p).and_then(Value::as_str).and_then(|x| x.parse::<f64>().ok()) == Some(0.0);
    Some(Model {
        key: format!("{}::{id}", s.id),
        id: id.into(),
        name: m["name"].as_str().map(clean_name).unwrap_or_else(|| id.to_string()),
        source: s.id.clone(),
        source_name: s.name.clone(),
        place: place(s),
        vision_override: None,
        vision: has("/architecture/input_modalities", "image").unwrap_or_else(|| sees(id) || ["gpt-4o", "gpt-4.1", "gpt-5", "gpt-6", "grok-4", "grok-5", "vision"].iter().any(|w| low.contains(w))),
        tools: has("/supported_parameters", "tools").unwrap_or(true),
        efforts: reasoning(s, m, id),
        top: None,
        memory: ["context_length", "context_window", "max_model_len"].iter().find_map(|k| m[*k].as_u64()),
        most: None,
        wanted: None,
        loaded: false,
        free: zero("/pricing/prompt") && zero("/pricing/completion"),
        vllm: false,
    })
}

/// "Google: Gemma 4 (free)" becomes "Gemma 4": who made it and the price are shown elsewhere.
fn clean_name(name: &str) -> String {
    let name = name.split_once(": ").map_or(name, |(_, n)| n);
    name.trim_end_matches("(free)").trim().to_string()
}

fn reasoning(s: &Service, m: &Value, id: &str) -> Vec<String> {
    if s.kind == "openrouter" {
        let Some(r) = m.get("reasoning").filter(|r| r.is_object()) else {
            let can = m["supported_parameters"].as_array().is_some_and(|a| a.iter().any(|x| x == "reasoning"));
            return if can { efforts(&["off", "low", "medium", "high"]) } else { vec![] };
        };
        let mut offered: Vec<&str> = match r.get("supported_efforts") {
            Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).collect(),
            // it takes any level and finds the closest one itself
            Some(Value::Null) => vec!["low", "medium", "high", "xhigh"],
            _ => vec!["on"],
        };
        if r["mandatory"] == true {
            offered.retain(|e| *e != "none");
        } else {
            offered.push("off");
        }
        return known_efforts(offered);
    }
    named::levels(id)
}

pub fn route(s: &Service, model: &Model) -> Route {
    let dialect = match s.kind.as_str() {
        "claude" => Dialect::Claude,
        "gemini" => Dialect::Gemini,
        "openrouter" => Dialect::OpenRouter,
        "openai" if named::thinks_at_openai(&model.id) => Dialect::Responses,
        _ if model.vllm => Dialect::LlamaCpp,
        _ => Dialect::OpenAi,
    };
    Route { dialect, url: s.url.clone(), model: model.id.clone(), memory: model.memory, ask_memory: None }
}
