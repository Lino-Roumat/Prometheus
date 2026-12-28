//! What a pretend model sees in a picture of a game, see core/src/eyes. It knows the four pictures every model is tested
//! with, and says of any other what the test wants.

use super::Shared;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;

const FINE: [&[u8]; 2] = [include_bytes!("../../../core/src/eyes/known/paddles.jpg"), include_bytes!("../../../core/src/eyes/known/puzzle.jpg")];
const WORDS: &[u8] = include_bytes!("../../../core/src/eyes/known/words-over-it.jpg");
const PLATFORMS: &[u8] = include_bytes!("../../../core/src/eyes/known/no-platforms.jpg");

/// None when it isn't asked about a picture.
pub fn said(b: &Value, state: &Shared) -> Option<String> {
    let last = b["messages"].as_array()?.last()?;
    // Ollama has the pictures beside the words
    let part = |name: &str| last["content"].as_array().and_then(|parts| parts.iter().find(|p| p["type"] == name));
    let words = last["content"].as_str().or_else(|| part("text")?["text"].as_str())?;
    if !words.starts_with("This is a picture of a small game") {
        return None;
    }
    let sees = state.sees.lock().unwrap().clone();
    if sees.blind {
        return Some("WRONG: Something is cut off at the edge.".into());
    }
    let picture = last["images"][0].as_str().or_else(|| Some(part("image_url")?["image_url"]["url"].as_str()?.split_once("base64,")?.1))?;
    let data = STANDARD.decode(picture).ok()?;
    Some(match () {
        _ if FINE.contains(&data.as_slice()) => "FINE".into(),
        _ if data == WORDS => "WRONG: The words cover the game.".into(),
        _ if data == PLATFORMS => "**WRONG:** The platforms can hardly be seen.".into(),
        _ => sees.wrong.map_or("FINE".into(), |w| format!("WRONG: {w}")),
    })
}

#[derive(Default, Clone)]
pub struct Sees {
    /// What it says is wrong with a game.
    pub wrong: Option<String>,
    /// It calls every picture wrong, as small models do.
    pub blind: bool,
}
