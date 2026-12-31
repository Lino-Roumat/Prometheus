//! Tools a model may ask for, and reading what it asks.

use super::Piece;
use crate::problem::Problem;
use serde_json::{json, Value};

/// What a model is told about a tool.
#[derive(Debug, Clone)]
pub struct ToolSpec {
    pub name: &'static str,
    pub about: String,
    /// A JSON schema.
    pub inputs: Value,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ToolCall {
    /// Ties the result to the call.
    pub id: String,
    pub name: String,
    /// JSON as the model wrote it, which is not always right.
    pub inputs: String,
}

/// The first letters of an id, in the only form every model accepts for a call.
pub fn call_id(id: &str) -> String {
    id.chars().filter(char::is_ascii_alphanumeric).take(9).collect()
}

impl ToolCall {
    /// None when the model did not write an object.
    pub fn read_inputs(&self) -> Option<Value> {
        if self.inputs.trim().is_empty() {
            return Some(json!({}));
        }
        match serde_json::from_str(&self.inputs) {
            Ok(Value::Object(o)) => Some(Value::Object(o)),
            // some models wrap the object in a text once more
            Ok(Value::String(s)) => serde_json::from_str(&s).ok().filter(Value::is_object),
            _ => None,
        }
    }

    /// For giving the call back: some servers fail on inputs that aren't an object.
    pub fn tidy_inputs(&self) -> Value {
        self.read_inputs().unwrap_or_else(|| json!({}))
    }
}

/// Enough of a call to know what it is about. The rest can be a whole file.
const BEGINNING: usize = 2000;

/// The words and numbers a model has written to their end at the beginning of a call, by their names.
pub fn begun(inputs: &str) -> Value {
    /// What stands here, and what comes after it.
    fn one(s: &str) -> Option<(Value, &str)> {
        let mut all = serde_json::Deserializer::from_str(s).into_iter::<Value>();
        let said = all.next()?.ok()?;
        let after = s[all.byte_offset()..].trim_start();
        // a number may still go on
        (said.is_string() || after.starts_with([',', '}'])).then_some((said, after))
    }
    let (mut out, mut rest) = (serde_json::Map::new(), inputs.trim_start().strip_prefix('{').unwrap_or_default());
    while let Some((Value::String(name), after)) = one(rest) {
        let Some((said, after)) = after.strip_prefix(':').and_then(one) else { break };
        out.insert(name, said);
        rest = after.strip_prefix(',').unwrap_or_default();
    }
    Value::Object(out)
}

/// One long text of a call that is not at its end, as far as it is there, with what came before it.
pub fn half(inputs: &str, name: &str) -> Option<(Value, String)> {
    let before = begun(inputs);
    if let Some(whole) = before[name].as_str() {
        return Some((before.clone(), whole.into()));
    }
    // the names before it are whole, so the first one like this outside of a text is the one
    let done = before.as_object()?.values().filter_map(|v| serde_json::to_string(v).ok()).map(|v| v.len()).sum::<usize>();
    let key = format!("\"{name}\"");
    let at = inputs.match_indices(&key).map(|(n, _)| n).find(|n| *n >= done)?;
    let mut raw = inputs[at + key.len()..].trim_start().strip_prefix(':')?.trim_start();
    // a sign that is written as several, such as \u00e9, may only be there in part
    for _ in 0..12 {
        if let Ok(text) = serde_json::from_str::<String>(&format!("{raw}\"")) {
            return Some((before, text));
        }
        raw = &raw[..raw.char_indices().next_back()?.0];
    }
    None
}

/// Calls arrive in bits, several at the same time.
#[derive(Default)]
pub struct Calls {
    /// With the number the server gave each.
    list: Vec<(Option<u64>, ToolCall)>,
}

impl Calls {
    /// Takes what a bit of the answer holds under "tool_calls".
    pub fn add(&mut self, delta: &Value, on: &mut (dyn FnMut(Piece) + Send)) {
        for c in delta.get("tool_calls").and_then(Value::as_array).into_iter().flatten() {
            let get = |path: &str| c.pointer(path).and_then(Value::as_str).unwrap_or("");
            let (id, name) = (get("/id"), get("/function/name"));
            let number = c.get("index").and_then(Value::as_u64);
            let known = match number {
                // servers that send whole calls sometimes number them all 0
                Some(_) => self.list.iter().rposition(|(n, k)| *n == number && (id.is_empty() || k.id == id)),
                None if !id.is_empty() => self.list.iter().rposition(|(_, k)| k.id == id),
                None if name.is_empty() => self.list.len().checked_sub(1),
                None => None,
            };
            let at = known.unwrap_or_else(|| {
                self.list.push((number, ToolCall { id: id.into(), ..ToolCall::default() }));
                self.list.len() - 1
            });
            let call = &mut self.list[at].1;
            if call.name.is_empty() {
                call.name = name.into();
            }
            let from = call.inputs.len();
            match c.pointer("/function/arguments") {
                Some(Value::String(s)) => call.inputs.push_str(s),
                Some(v) if !v.is_null() => call.inputs = v.to_string(),
                _ => {}
            }
            if !call.name.is_empty() && (!name.is_empty() || call.inputs.len() < BEGINNING) {
                let end = call.inputs.floor_char_boundary(BEGINNING);
                on(Piece::Calling(call.name.clone(), call.inputs[..end].into()));
            }
            on(Piece::Inputs(call.inputs[from.min(call.inputs.len())..].into()));
        }
    }

    /// Hands over the calls, or when the model was cut off, only the name of the one it was writing.
    pub fn end(self, cut_short: bool, on: &mut (dyn FnMut(Piece) + Send)) -> Option<String> {
        if cut_short {
            return self.list.into_iter().last().map(|(_, c)| c.name);
        }
        for (_, mut call) in self.list {
            if call.name.is_empty() {
                continue;
            }
            if call.id.is_empty() {
                call.id = call_id(&crate::store::new_id());
            }
            on(Piece::Call(call));
        }
        None
    }
}

/// Recognises the refusal of a model that can't use tools.
pub fn explain(p: Problem, had_tools: bool) -> Problem {
    let said = p.detail.as_deref().unwrap_or("").to_lowercase();
    let about_tools = ["support tool", "supports tool", "tool use", "tool_choice", "tools is not", "tools are not", "function calling", "--jinja"].iter().any(|w| said.contains(w));
    if had_tools && about_tools && !matches!(p.code.as_str(), "limit_reached" | "no_credit" | "key_refused") {
        return Problem { code: "no_tools".into(), ..p };
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_can_be_read_while_it_is_written() {
        let all = serde_json::to_string(&json!({ "path": "a \"text\".html", "text": "<p>\"Été\"\n😀</p>" })).unwrap().replace('😀', "\\ud83d\\ude00");
        let texts: Vec<String> = all.char_indices().filter_map(|(n, _)| half(&all[..n], "text")).map(|(_, t)| t).collect();
        assert!(texts.windows(2).all(|t| t[1].starts_with(&t[0])) && texts.first().unwrap().is_empty(), "{texts:?}");
        assert_eq!(texts.last().unwrap(), "<p>\"Été\"\n😀</p>");
        assert_eq!(half(&all, "text").unwrap().0["path"], "a \"text\".html");
        assert!(half("{\"path\": \"a", "text").is_none() && half("", "text").is_none());
    }

    fn read(bits: &[Value]) -> Vec<ToolCall> {
        let mut calls = Calls::default();
        bits.iter().for_each(|b| calls.add(&json!({ "tool_calls": [b] }), &mut |_| {}));
        let mut out = vec![];
        calls.end(false, &mut |p| if let Piece::Call(c) = p { out.push(c) });
        out
    }

    fn call(id: &str, name: &str, inputs: &str) -> ToolCall {
        ToolCall { id: id.into(), name: name.into(), inputs: inputs.into() }
    }

    #[test]
    fn bits_of_two_calls_are_put_together() {
        let got = read(&[
            json!({ "index": 0, "id": "a", "function": { "name": "find", "arguments": "" } }),
            json!({ "index": 0, "function": { "arguments": "{\"x\":" } }),
            json!({ "index": 1, "id": "b", "function": { "name": "read", "arguments": "{}" } }),
            json!({ "index": 0, "function": { "arguments": "1}" } }),
        ]);
        assert_eq!(got, [call("a", "find", "{\"x\":1}"), call("b", "read", "{}")]);
    }

    #[test]
    fn what_a_call_is_about_is_known_before_its_end() {
        for (inputs, known) in [
            ("", json!({})),
            ("{\"path\": \"src/a", json!({})),
            ("{\"path\": \"src/a \\\"b\\\".js\", \"text\": \"let x", json!({ "path": "src/a \"b\".js" })),
            ("{\"a\":\"1\",\"b\":\"2\"}", json!({ "a": "1", "b": "2" })),
            ("{\"n\": 3, \"b\": \"2\"", json!({ "n": 3, "b": "2" })),
            ("{\"b\": \"2\", \"n\": 3", json!({ "b": "2" })),
            ("[\"a\"", json!({})),
        ] {
            assert_eq!(begun(inputs), known, "{inputs}");
        }
        let mut seen = vec![];
        let mut calls = Calls::default();
        let mut bit = |v: Value| calls.add(&json!({ "tool_calls": [{ "index": 0, "function": v }] }), &mut |p| if let Piece::Calling(name, inputs) = p { seen.push((name, inputs.len())) });
        bit(json!({ "name": "write_file", "arguments": "" }));
        (0..3).for_each(|_| bit(json!({ "arguments": "x".repeat(1500) })));
        assert_eq!(seen, [("write_file".to_string(), 0), ("write_file".to_string(), 1500)]);
    }

    #[test]
    fn whole_calls_numbered_alike_stay_apart() {
        let one = |id: &str| json!({ "index": 0, "id": id, "function": { "name": "read", "arguments": "{}" } });
        assert_eq!(read(&[one("a"), one("b")]).len(), 2);
        // Ollama: no ids, inputs as an object
        let bare = json!({ "function": { "name": "read", "arguments": { "x": 1 } } });
        let got = read(&[bare.clone(), bare]);
        assert_eq!((got.len(), got[0].inputs.as_str()), (2, "{\"x\":1}"));
        assert_ne!(got[0].id, got[1].id);
    }

    #[test]
    fn wrong_inputs_are_noticed_and_never_sent_back() {
        assert_eq!(call("", "", "").read_inputs(), Some(json!({})));
        assert_eq!(call("", "", "\"{\\\"a\\\":1}\"").read_inputs(), Some(json!({ "a": 1 })));
        for bad in ["{\"a\":", "[1]", "hello"] {
            assert_eq!(call("", "", bad).read_inputs(), None);
            assert_eq!(call("", "", bad).tidy_inputs(), json!({}));
        }
    }

    #[test]
    fn a_model_without_tools_is_recognised() {
        let p = |code: &str, said: &str| explain(Problem::new(code).detail(said), true).code;
        assert_eq!(p("refused", "registry.ollama.ai/library/gemma3 does not support tools"), "no_tools");
        assert_eq!(p("model_missing", "No endpoints found that support tool use"), "no_tools");
        assert_eq!(p("server_error", "tools param requires --jinja flag"), "no_tools");
        assert_eq!(p("refused", "Bad temperature"), "refused");
    }
}
