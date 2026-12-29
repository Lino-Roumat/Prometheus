//! How much models in Ollama and LM Studio hold, as the person chose it.

mod common;
use common::*;
use serde_json::{json, Value};
use std::sync::atomic::Ordering::SeqCst;

const MISTRAL: &str = "lmstudio::mistral-small";

async fn choose(t: &Trial, size: &str) {
    t.call("set", json!({ "key": "localMemory", "value": size })).await;
}

/// Asks and gives back the answer, once it is done.
async fn answer(t: &Trial, model: &str) -> Value {
    let id = t.ask(None, model, "hi").await;
    t.done(&id).await
}

fn loads(t: &Trial) -> Vec<u64> {
    t.world.state.loads.lock().unwrap().iter().map(|b| b["context_length"].as_u64().unwrap()).collect()
}

#[tokio::test]
async fn ollama_is_told_the_chosen_size_and_the_usage_shows_it() {
    let t = Trial::new(&["ollama"]).await;
    for (size, holds) in [(None, 16_384), (Some("large"), 32_768), (Some("largest"), 65_536), (Some("normal"), 16_384), (Some("nonsense"), 16_384)] {
        if let Some(size) = size {
            choose(&t, size).await;
        }
        let m = answer(&t, GEMMA).await;
        assert_eq!((&m["state"], &m["usage"]["limit"]), (&json!("done"), &json!(holds)), "{size:?}");
        assert_eq!(t.world.state.questions("ollama").pop().unwrap()["options"]["num_ctx"], holds, "{size:?}");
    }
}

#[tokio::test]
async fn a_small_model_is_never_asked_to_hold_more_than_it_can() {
    let t = Trial::new(&["ollama"]).await;
    choose(&t, "largest").await;
    assert_eq!(answer(&t, "ollama::qwen3:8b").await["usage"]["limit"], 4096);
    assert_eq!(t.world.state.questions("ollama").pop().unwrap()["options"]["num_ctx"], 4096);
}

#[tokio::test]
async fn lm_studio_loads_a_model_again_only_when_the_size_changes() {
    let t = Trial::new(&["lmstudio"]).await;
    answer(&t, MISTRAL).await;
    answer(&t, MISTRAL).await;
    assert_eq!(loads(&t), [16_384]);
    choose(&t, "large").await;
    assert_eq!(answer(&t, MISTRAL).await["usage"]["limit"], 32_768);
    answer(&t, MISTRAL).await;
    assert_eq!(loads(&t), [16_384, 32_768]);
    choose(&t, "normal").await;
    assert_eq!(answer(&t, MISTRAL).await["usage"]["limit"], 16_384);
    assert_eq!(loads(&t), [16_384, 32_768, 16_384]);
}

#[tokio::test]
async fn a_size_set_in_lm_studio_stays_until_the_person_chooses_one_here() {
    let t = Trial::new(&["lmstudio"]).await;
    t.world.state.loaded.lock().unwrap().push(("lmstudio".into(), "mistral-small".into()));
    t.world.state.holds.store(50_000, SeqCst);
    assert_eq!(answer(&t, MISTRAL).await["usage"]["limit"], 50_000);
    assert!(loads(&t).is_empty());
    choose(&t, "largest").await;
    assert_eq!(answer(&t, MISTRAL).await["usage"]["limit"], 65_536);
    assert_eq!(loads(&t), [65_536]);
}

#[tokio::test]
async fn lm_studio_that_gives_less_is_not_asked_again_and_again() {
    let t = Trial::new(&["lmstudio"]).await;
    t.world.state.gives.store(20_000, SeqCst);
    choose(&t, "large").await;
    for _ in 0..3 {
        assert_eq!(answer(&t, MISTRAL).await["usage"]["limit"], 20_000, "what it really holds");
    }
    assert_eq!(loads(&t), [32_768]);
}

#[tokio::test]
async fn a_model_that_does_not_fit_says_so_and_works_again_with_a_smaller_size() {
    for (app, name, model) in [("ollama", "Ollama", GEMMA), ("lmstudio", "LM Studio", MISTRAL)] {
        let t = Trial::new(&[app]).await;
        t.world.state.room.store(40_000, SeqCst);
        choose(&t, "largest").await;
        let m = answer(&t, model).await;
        assert_eq!((&m["problem"]["code"], &m["problem"]["app"]), (&json!("no_room"), &json!(name)), "{m}");
        choose(&t, "large").await;
        assert_eq!(answer(&t, model).await["state"], "done", "{app}");
    }
}
