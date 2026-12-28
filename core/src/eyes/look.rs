//! A model looks at the pictures of a game. Small ones see mistakes where there are none, and a repair of something that
//! was fine breaks it. So a model first judges four known pictures, once. Only one that is right about all of them is
//! asked, and only what it sees at two moments of a game counts.

use super::{Bench, LOOK};
use crate::chat::rounds::LOOKED;
use crate::chat::{Draft, Job};
use crate::problem::Result;
use crate::store::{StepState, PRIVATE};
use crate::wire::{self, Piece, Picture, Request, Turn};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::sync::Mutex;

/// Tried with Qwen3.5 4B and Gemma 4 12B on 20 pictures. Neither passes the test below.
const ASK: &str = "This is a picture of a small game that you just wrote, taken while it was played. Look at it like somebody who wants to play it. Is something clearly wrong with how it looks, such as a figure or a wall that can hardly be seen, words that cover the game or can't be read, something that stands in the ground or is cut off, or a game that is empty, tiny or smeared? Plain squares, simple colours and empty space are fine. Answer \"FINE\" when nothing is clearly wrong. Otherwise answer \"WRONG:\" and say in one sentence what you see.";

/// Known pictures, and one of the words that name what is wrong in them. None when nothing is.
const KNOWN: [(&[u8], &[&str]); 4] = [
    (include_bytes!("known/paddles.jpg"), &[]),
    (include_bytes!("known/words-over-it.jpg"), &["text", "word", "instruction", "message", "sentence", "letter"]),
    (include_bytes!("known/puzzle.jpg"), &[]),
    (include_bytes!("known/no-platforms.jpg"), &["platform", "ground", "wall", "floor", "block", "ledge", "tile"]),
];
/// Room for one sentence.
const LONGEST: u32 = 200;

/// What a model said about one picture.
#[derive(Debug, PartialEq)]
pub enum Judge {
    Fine,
    Wrong(String),
}

pub(super) fn judged(said: &str) -> Judge {
    let said = said.trim().trim_matches(['*', '"', '`']);
    let at = said.to_uppercase().find("WRONG").filter(|at| said.is_char_boundary(*at));
    let what = at.and_then(|at| said.get(at + 5..)).map(|w| w.trim_start_matches([':', '*', ' ', '"', '\n']).trim_end_matches(['*', '"']).trim());
    match what {
        Some(w) if !w.is_empty() => Judge::Wrong(w.lines().next().unwrap_or(w).chars().take(300).collect()),
        _ => Judge::Fine,
    }
}

impl Job {
    /// Returns what the model is told when something looks wrong. At most once in an answer.
    pub(super) async fn look(&self, bench: &mut Bench, name: &str, pictures: &[Vec<u8>], draft: &Mutex<Draft>) -> Result<Option<String>> {
        let key = format!("{PRIVATE}eyes:{}", self.model.key);
        let able = self.all.store.setting(&key)?;
        let Some(eyes) = bench.eyes.as_mut().filter(|e| !e.looked && self.model.vision && !pictures.is_empty() && able != Some(Value::Bool(false))) else { return Ok(None) };
        eyes.looked = true;
        let mut step = self.begin(bench, draft, LOOK, json!({ "name": name, "itself": true }))?;
        // a model app that breaks down here must not cost the answer
        let found = match able {
            Some(_) => self.both(bench, pictures).await,
            None => match self.can_judge(bench).await {
                Ok(able) => {
                    self.all.store.set_setting(&key, &json!(able))?;
                    step.0.shown["able"] = json!(able);
                    if able { self.both(bench, pictures).await } else { Ok(None) }
                }
                Err(p) => Err(p),
            },
        };
        let Ok(found) = found else {
            self.end(step, StepState::Failed)?;
            return Ok(None);
        };
        step.0.shown["found"] = json!(found);
        self.end(step, StepState::Done)?;
        Ok(found.map(|what| format!("{LOOKED} You looked at pictures of {name}, taken while it was played, and said: \"{what}\"\n\nCheck in its code whether that is so. If it is, repair it now, the same way you changed it before. If it is not, change nothing and answer only: I played it, and it looks as it should.")))
    }

    async fn can_judge(&self, bench: &Bench) -> Result<bool> {
        for (picture, wrong) in KNOWN {
            let right = match self.judge(bench, picture).await? {
                Judge::Fine => wrong.is_empty(),
                Judge::Wrong(what) => wrong.iter().any(|w| what.to_lowercase().contains(w)),
            };
            if !right {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Something that is only wrong for a moment is a part of the game.
    async fn both(&self, bench: &Bench, pictures: &[Vec<u8>]) -> Result<Option<String>> {
        let mut found = None;
        for picture in pictures.iter().take(2) {
            let Judge::Wrong(what) = self.judge(bench, picture).await? else { return Ok(None) };
            found.get_or_insert(what);
        }
        Ok(found)
    }

    async fn judge(&self, bench: &Bench, picture: &[u8]) -> Result<Judge> {
        let route = &bench.desk.route;
        let turn = Turn { pictures: vec![Picture { mime: "image/jpeg".into(), base64: STANDARD.encode(picture) }], ..Turn::new("user", ASK) };
        let request = Request {
            dialect: route.dialect,
            url: route.url.clone(),
            key: bench.desk.key.clone(),
            model: route.model.clone(),
            turns: vec![turn],
            effort: self.model.effort("off"),
            memory: route.ask_memory,
            max_tokens: Some(LONGEST),
            temperature: Some(0.0),
            tools: vec![],
            no_more_tools: false,
        };
        let mut said = String::new();
        wire::stream(&request, &mut |p| if let Piece::Text(t) = p { said.push_str(&t) }).await.map_err(|p| p.app(&self.model.source_name))?;
        Ok(judged(&said))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_model_says_about_a_picture_is_understood() {
        assert_eq!(judged("FINE"), Judge::Fine);
        assert_eq!(judged("**FINE**\n"), Judge::Fine);
        assert_eq!(judged("WRONG: The knight stands in the ground."), Judge::Wrong("The knight stands in the ground.".into()));
        assert_eq!(judged("**WRONG:** \"The words cover it.\"\nMore words."), Judge::Wrong("The words cover it.\"".into()));
        // it found nothing to name
        assert_eq!(judged("Wrong:"), Judge::Fine);
        assert_eq!(judged(""), Judge::Fine);
    }
}
