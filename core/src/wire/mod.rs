//! Sending a conversation to a model and reading its answer as it is written.

pub mod http;
mod ollama;
mod online;
pub(crate) mod native;
mod openai;
mod responses;
mod think;
mod tools;

pub use tools::{begun, half, call_id, ToolCall, ToolSpec};

use crate::problem::{Problem, Result};
use futures_util::StreamExt;
use serde_json::Value;
use std::time::Instant;

/// A bit of an answer, in the order it was written.
#[derive(Debug, PartialEq)]
pub enum Piece {
    Thinking(String),
    Text(String),
    /// It is writing such a call now: the name of the tool and the beginning of its inputs. Only to show what it does.
    Calling(String, String),
    /// The next bit of those inputs, however long they are.
    Inputs(String),
    /// The model wants a tool to be used. Comes after everything else it wrote.
    Call(ToolCall),
    /// Its thinking in the service's own form. Some models need it back, unchanged, with the tool's result.
    Sealed(Vec<Value>),
}

/// How the other program expects to be spoken to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dialect {
    /// The common "chat completions" way, used by nearly everyone.
    OpenAi,
    Claude,
    Gemini,
    /// The same, with OpenRouter's own way of setting the reasoning effort.
    OpenRouter,
    /// The same, with the way llama.cpp and vLLM turn thinking off.
    LlamaCpp,
    /// OpenAI's newer way. In the common one its models take no tools once they think.
    Responses,
    /// Ollama's own way, the only one where it accepts a thinking level.
    Ollama,
}

#[derive(Debug, Clone, Default)]
pub struct Turn {
    /// "system", "user", "assistant" or "tool".
    pub role: &'static str,
    pub text: String,
    pub pictures: Vec<Picture>,
    /// The tools an "assistant" turn asked for. Each is followed by a "tool" turn with the result.
    pub calls: Vec<ToolCall>,
    /// The call a "tool" turn is the result of.
    pub of: Option<ToolCall>,
    /// What the model thought before its calls. Only given back while the same answer goes on.
    pub thinking: String,
    pub sealed: Vec<Value>,
    /// A "user" turn that the person did not write: Prometheus keeps the model going.
    pub aside: bool,
}

impl Turn {
    pub fn new(role: &'static str, text: impl Into<String>) -> Turn {
        Turn { role, text: text.into(), ..Turn::default() }
    }
}

#[derive(Debug, Clone)]
pub struct Picture {
    pub mime: String,
    pub base64: String,
}

pub struct Request {
    pub dialect: Dialect,
    pub url: String,
    pub key: Option<String>,
    pub model: String,
    pub turns: Vec<Turn>,
    /// "off", "on", or a level such as "low". None when the model has no such choice.
    pub effort: Option<String>,
    /// The size of the model's memory, for servers that must be told.
    pub memory: Option<u64>,
    pub max_tokens: Option<u32>,
    /// 0 for the same careful reply each time. None leaves the choice to the model app.
    pub temperature: Option<f32>,
    pub tools: Vec<ToolSpec>,
    /// Keeps the tools in view, because the conversation used them, but asks for an answer now.
    pub no_more_tools: bool,
}

/// Actual measurements supplied by the provider, not the stream-based speed estimate.
#[derive(Debug, Default, PartialEq)]
pub struct ProviderTiming {
    pub prompt_ms: Option<u64>,
    pub generation_ms: Option<u64>,
    pub load_ms: Option<u64>,
    pub evaluated_tokens: Option<u64>,
    pub cached_tokens: Option<u64>,
}

/// How a model stopped writing.
#[derive(Debug, Default, PartialEq)]
pub struct Ended {
    pub timing: ProviderTiming,
    pub first_output_ms: Option<u64>,
    /// Provider-reported OpenRouter charge in billionths of a credit.
    pub credit_nanos: Option<u64>,
    /// It hit a length limit and was not finished.
    pub cut_short: bool,
    /// Prometheus ended it, because it wrote the same line without an end.
    pub stuck: bool,
    /// The tool it was asking for at that moment. The call is dropped: half a call must not be carried out.
    pub during: Option<String>,
    /// How many tokens it read, when its app says so.
    pub read: Option<u64>,
    pub written: Option<u64>,
    /// How many of those were thinking that the app counts but does not show.
    pub unseen: u64,
    /// How long it wrote, without the time it read before.
    pub writing_ms: Option<u64>,
}

/// Times the writing for apps that don't, from the first bit to the last.
#[derive(Default)]
struct Clock {
    bits: u64,
    first: Option<Instant>,
    last: Option<Instant>,
}

impl Clock {
    fn heard(&mut self, now: Instant) {
        self.bits += 1;
        self.first.get_or_insert(now);
        self.last = Some(now);
    }

    /// None when it came in so few bits that this says nothing.
    fn ms(&self) -> Option<u64> {
        let time = self.last?.duration_since(self.first?).as_millis() as u64;
        // the time before the first bit is not known, so it gets as much as the others
        (self.bits >= 4 && time > 0).then(|| time * self.bits / (self.bits - 1))
    }
}

/// Dropping the returned future closes the connection, which is how an answer is stopped.
pub async fn stream(r: &Request, on: &mut (dyn FnMut(Piece) + Send)) -> Result<Ended> {
    let cloud = matches!(r.dialect, Dialect::OpenRouter | Dialect::Responses | Dialect::Claude | Dialect::Gemini)
        || http::place_of(&r.url) == crate::models::Place::Cloud;
    let start = Instant::now();
    let mut first = None;
    let mut forward = |piece: Piece| {
        if first.is_none() && match &piece {
            Piece::Thinking(t) | Piece::Text(t) | Piece::Inputs(t) => !t.is_empty(),
            Piece::Calling(name, inputs) => !name.is_empty() || !inputs.is_empty(),
            Piece::Call(_) => true,
            Piece::Sealed(_) => false,
        } {
            first = Some(start.elapsed().as_millis() as u64);
        }
        on(piece);
    };
    let done = if cloud { online::stream(r, &mut forward).await } else { once(r, &mut forward).await };
    done.map(|mut end| {
        end.first_output_ms = first;
        end
    }).map_err(|p| tools::explain(p, !r.tools.is_empty()).hide(r.key.as_deref()))
}

async fn once(r: &Request, on: &mut (dyn FnMut(Piece) + Send)) -> Result<Ended> {
    match r.dialect {
        Dialect::Claude | Dialect::Gemini => native::stream(r, on).await,
        Dialect::Ollama => ollama::stream(r, on).await,
        Dialect::Responses => responses::stream(r, on).await,
        _ => openai::stream(r, on).await,
    }
}

/// More than a million bits of an answer, which no model writes. A broken service could go on for ever.
const LONGEST: usize = 256 * 1024 * 1024;

/// Reads a reply line by line as it arrives. `line` returns true when the answer is complete.
async fn lines(reply: reqwest::Response, mut line: impl FnMut(&str) -> Result<bool>) -> Result<()> {
    let mut body = reply.bytes_stream();
    let mut held: Vec<u8> = vec![];
    let mut all = 0;
    while let Some(chunk) = body.next().await {
        let chunk = chunk.map_err(|e| Problem { code: "connection_lost".into(), ..http::unreachable(e) })?;
        // no line ended in what was there before
        let mut from = held.len();
        held.extend_from_slice(&chunk);
        while let Some(end) = held[from..].iter().position(|&b| b == b'\n') {
            let raw: Vec<u8> = held.drain(..=from + end).collect();
            from = 0;
            if line(String::from_utf8_lossy(&raw).trim())? {
                return Ok(());
            }
        }
        all += chunk.len();
        if held.len() > http::LARGEST || all > LONGEST {
            return Err(Problem::new("reply_too_big"));
        }
    }
    // some servers leave out the last line break
    if line(String::from_utf8_lossy(&held).trim())? {
        return Ok(());
    }
    Err(Problem::new("connection_lost"))
}

fn text<'a>(v: &'a Value, path: &str) -> &'a str {
    v.pointer(path).and_then(Value::as_str).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn an_answer_without_an_end_is_left() {
        let heard = async |body: String| {
            let mut heard = vec![];
            let end = lines(http::pretend(200, body).await, |l| {
                heard.push(l.len());
                Ok(l == "end")
            });
            (end.await.map_err(|p| p.code), heard)
        };
        assert_eq!(heard("one\ntwo two\n\nend\nmore".into()).await, (Ok(()), vec![3, 7, 0, 3]));
        assert_eq!(heard("one\nend".into()).await, (Ok(()), vec![3, 3]));
        assert_eq!(heard("one\ntwo".into()).await, (Err("connection_lost".into()), vec![3, 3]));
        assert_eq!(heard("x".repeat(http::LARGEST + 1)).await, (Err("reply_too_big".into()), vec![]));
        let (end, heard) = heard(format!("{}\n", "x".repeat(1 << 20)).repeat(300)).await;
        assert!(end == Err("reply_too_big".into()) && heard.len() < 300);
    }

    #[test]
    fn the_clock_starts_with_the_first_word() {
        let mut c = Clock::default();
        let start = Instant::now();
        assert_eq!(c.ms(), None);
        for n in 0..5 {
            c.heard(start + Duration::from_millis(60_000 + n * 100));
        }
        assert_eq!(c.ms(), Some(500), "a minute of reading is no part of it");
        let mut whole = Clock::default();
        whole.heard(start);
        whole.heard(start + Duration::from_millis(3));
        assert_eq!(whole.ms(), None, "an answer that comes in one piece can't be timed");
    }
}
