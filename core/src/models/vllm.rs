//! vLLM, a server that is added by its address. It doesn't tell how far a model can think, but it shows what a
//! question becomes in the model's own words. Levels that leave the question as it was do nothing.

use super::{known_efforts, named, top_effort};
use crate::wire::http;
use futures_util::future::join_all;
use serde_json::{json, Value};
use std::time::Duration;

/// What one question becomes, or None when the model refuses that level.
type Shape = Option<Value>;

pub fn runs(m: &Value) -> bool {
    m["owned_by"] == "vllm"
}

/// The levels the model takes, and the one Max uses.
pub async fn levels(url: &str, key: Option<&str>, id: &str) -> (Vec<String>, Option<String>) {
    let known = named::levels(id);
    if !known.is_empty() {
        return (known, None);
    }
    let ask = |thinks: bool, effort: Option<&'static str>| async move {
        // older versions only read what is meant for the template
        let mut told = json!({ "enable_thinking": thinks });
        let mut body = json!({ "model": id, "messages": [{ "role": "user", "content": "Hi" }] });
        if let Some(e) = effort {
            told["reasoning_effort"] = json!(e);
            // it refuses a level it has never heard of before the template sees it
            if e != MADE_UP {
                body["reasoning_effort"] = json!(e);
            }
        }
        body["chat_template_kwargs"] = told;
        let root = url.trim_end_matches("/v1");
        let mut said = http::post(&format!("{root}/tokenize"), key, &body, Duration::from_secs(10)).await.ok()?;
        said["tokens"].is_array().then(|| said["tokens"].take())
    };
    let all = [(false, None), (true, None), (false, Some("none")), (true, Some(MADE_UP))].into_iter().chain(SCALE.map(|e| (true, Some(e))));
    let mut shapes = join_all(all.map(|(thinks, effort)| ask(thinks, effort))).await.into_iter();
    let mut next = || shapes.next().flatten();
    let seen = Seen { off: next(), on: next(), none: next(), made_up: next(), levels: SCALE.map(|_| next()) };
    let offers = seen.offers();
    (known_efforts(offers.iter().copied()), top_effort(offers))
}

const MADE_UP: &str = "prometheus";
/// Of two that do the same, the first here gives it its name.
const SCALE: [&str; 5] = ["high", "medium", "low", "xhigh", "max"];

struct Seen {
    /// With only the switch for thinking.
    off: Shape,
    on: Shape,
    none: Shape,
    made_up: Shape,
    /// In the order of `SCALE`.
    levels: [Shape; 5],
}

impl Seen {
    fn offers(&self) -> Vec<&'static str> {
        let switches = self.off.is_some() && self.on.is_some() && self.off != self.on;
        // a template that writes down any word says nothing about what the model has learned
        if self.made_up.is_some() && self.made_up != self.on && !self.levels.contains(&self.made_up) {
            return [&["off"][usize::from(!switches)..], &["low", "medium", "high"]].concat();
        }
        let mut kept: Vec<(&str, &Shape)> = vec![];
        for (name, shape) in SCALE.into_iter().zip(&self.levels) {
            if shape.is_some() && !kept.iter().any(|(_, k)| *k == shape) {
                kept.push((name, shape));
            }
        }
        // where "none" is the same as a level, it is only a word the model doesn't know
        let off = self.none.is_some() && !kept.iter().any(|(_, k)| **k == self.none);
        let mut out: Vec<&str> = match kept[..] {
            [(_, only)] if *only == self.on => vec!["on"],
            _ => kept.iter().map(|(n, _)| *n).collect(),
        };
        if off {
            out.push("off");
        }
        out
    }
}

/// Some models of a server are small additions to another one, and think as that one does.
pub fn parent<'a>(m: &'a Value, all: &'a [Value]) -> &'a Value {
    m["parent"].as_str().and_then(|p| all.iter().find(|o| o["id"] == p)).unwrap_or(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One number for each thing the question becomes, 0 when it is refused: with the switch off and on, "none", a
    /// made-up level, and then low to max.
    fn offers(n: [i64; 9]) -> String {
        let s = |i: usize| (n[i] > 0).then(|| json!([n[i]]));
        let seen = Seen { off: s(0), on: s(1), none: s(2), made_up: s(3), levels: [s(6), s(5), s(4), s(7), s(8)] };
        let o = seen.offers();
        format!("{} / {}", known_efforts(o.iter().copied()).join(" "), top_effort(o).unwrap_or_default())
    }

    #[test]
    fn the_shape_of_a_question_tells_the_levels() {
        // it can't think, or there is nothing to choose
        assert_eq!(offers([1; 9]), " / ");
        // Gemma 4: on or off
        assert_eq!(offers([1, 2, 1, 2, 2, 2, 2, 2, 2]), "off on / ");
        // Low, High and X-High. Medium is taken for High
        assert_eq!(offers([1, 3, 1, 3, 2, 3, 3, 4, 4]), "off low high xhigh / xhigh");
        // it refuses what it doesn't have
        assert_eq!(offers([1, 1, 1, 0, 0, 0, 2, 0, 0]), "off high / ");
        // it always thinks, and takes "none" for its highest level
        assert_eq!(offers([5, 5, 5, 5, 2, 3, 4, 5, 5]), "low medium high xhigh / xhigh");
        // it writes down every word
        assert_eq!(offers([1, 1, 3, 4, 5, 6, 7, 8, 9]), "low medium high / ");
        assert_eq!(offers([1, 2, 3, 4, 5, 6, 7, 8, 9]), "off low medium high / ");
        // an older server without this
        assert_eq!(offers([0; 9]), " / ");
    }
}
