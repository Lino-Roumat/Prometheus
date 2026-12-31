//! Finding, loading, switching and freeing models in every app.

mod common;
use axum::Router;
use common::*;
use prometheus_trial::sim::{World, KEY};
use serde_json::{json, Value};
use std::sync::atomic::Ordering::SeqCst;

fn source<'a>(all: &'a Value, id: &str) -> &'a Value {
    all.as_array().unwrap().iter().find(|s| s["id"] == id).unwrap_or_else(|| panic!("no {id}"))
}

fn names(s: &Value) -> Vec<&str> {
    s["models"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap()).collect()
}

#[tokio::test]
async fn every_open_app_is_found_with_its_models() {
    let t = Trial::new(&["strata", "ollama", "lmstudio", "llamacpp"]).await;
    let all = t.call("sources", json!({})).await;
    assert_eq!(names(source(&all, "strata")), ["Qwen 4 35B", "Gemma 4 12B", "broken-7b"]);
    assert_eq!(names(source(&all, "ollama")), ["gemma3", "qwen3:8b"]);
    assert_eq!(names(source(&all, "lmstudio")), ["GPT-OSS 20B", "Mistral Small"]);
    assert_eq!(names(source(&all, "llamacpp")), ["Qwen3-4B", "gemma-3-4b-it"]);
    assert!(all.as_array().unwrap().iter().all(|s| s["place"] == "local" && s["status"] == "ready"));
}

#[tokio::test]
async fn apps_that_are_not_here_are_not_shown() {
    let t = Trial::new(&[]).await;
    assert_eq!(t.call("sources", json!({})).await, json!([]));
}

#[tokio::test]
async fn an_app_that_is_busy_keeps_its_models() {
    let t = Trial::new(&["ollama"]).await;
    t.world.state.late.store(true, SeqCst);
    let all = t.call("sources", json!({})).await;
    let ollama = source(&all, "ollama");
    assert_eq!(names(ollama), ["gemma3", "qwen3:8b"]);
    assert_eq!((&ollama["status"], &ollama["problem"]["code"]), (&json!("trouble"), &json!("timed_out")));
    t.world.state.late.store(false, SeqCst);
    assert_eq!(source(&t.call("sources", json!({})).await, "ollama")["status"], "ready");
}

#[tokio::test]
async fn other_programs_on_the_same_address_are_not_shown() {
    for page in ["<html>My site</html>", "{\"hello\":\"world\"}", ""] {
        let mut world = World::new(&[]).await;
        let on = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", on.local_addr().unwrap());
        // the empty one answers "not found" to everything
        let routes = if page.is_empty() { Router::new() } else { Router::new().fallback(move || async move { page }) };
        tokio::spawn(async move { axum::serve(on, routes).await.unwrap() });
        world.addresses.ollama = url.clone();
        world.addresses.lmstudio = url.clone();
        world.addresses.llamacpp = url;
        let folder = tempfile::tempdir().unwrap();
        let found = open(folder.path(), &world, &Default::default()).call("sources", json!({})).await.unwrap();
        assert_eq!(found, json!([]), "{page}");
    }
}

#[tokio::test]
async fn models_are_loaded_and_switched_when_asked() {
    let t = Trial::new(&["strata", "lmstudio", "llamacpp"]).await;
    let pairs = [
        ("strata::qwen4-35b", "strata::gemma4-12b"),
        ("lmstudio::mistral-small", "lmstudio::openai/gpt-oss-20b"),
        ("llamacpp::ggml-org/Qwen3-4B-GGUF:Q4_K_M", "llamacpp::ggml-org/gemma-3-4b-it-GGUF:Q4_K_M"),
    ];
    for (one, two) in pairs {
        let id = t.ask(None, one, "hi").await;
        assert_eq!(t.done(&id).await["body"], "You said: hi", "{one}");
        t.ask(Some(&id), two, "again").await;
        let m = t.done(&id).await;
        assert_eq!((m["body"].as_str(), m["model"].as_str()), (Some("You said: again"), Some(two)));
        let app = one.split("::").next().unwrap();
        t.call("free_app", json!({ "id": app })).await;
    }
    assert!(t.world.state.loaded.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_model_that_cannot_load_says_why() {
    let t = Trial::new(&["strata"]).await;
    let id = t.ask(None, "strata::broken-7b", "hi").await;
    let p = t.done(&id).await["problem"].clone();
    assert_eq!(p, json!({ "code": "load_failed", "app": "Strata", "detail": "Not enough memory for this model" }));
}

#[tokio::test]
async fn an_online_service_needs_a_good_key_and_shows_chosen_models() {
    let t = Trial::new(&[]).await;
    let connect = |key: &str| json!({ "kind": "openrouter", "name": "OpenRouter", "url": format!("{}/v1", t.world.online), "key": key });
    assert_eq!(t.code("connect", connect("sk-bad")).await, "key_refused");
    assert_eq!(t.call("sources", json!({})).await, json!([]), "nothing is saved after a refusal");

    let v = t.call("connect", connect(KEY)).await;
    let offered: Vec<&str> = v["models"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap()).collect();
    assert_eq!(offered, ["Gemma 4 31B", "GLM 5", "Steady"]);
    let gemma = &v["models"][0];
    assert_eq!((&gemma["free"], &gemma["vision"], &gemma["efforts"]), (&json!(true), &json!(true), &json!(["off", "low", "high"])));
    t.call("choose_model", json!({ "id": "openrouter", "model": gemma, "on": true })).await;
    let all = t.call("sources", json!({})).await;
    assert_eq!(names(source(&all, "openrouter")), ["Gemma 4 31B"]);
    assert!(!all.to_string().contains(KEY), "the key never reaches the screen");

    let id = t.ask(None, "openrouter::google/gemma-4-31b:free", "hi").await;
    assert_eq!(t.done(&id).await["state"], "done");
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert_eq!(t.world.state.asked.lock().unwrap().len(), 1, "no extra request to name the chat");

    t.call("disconnect", json!({ "id": "openrouter" })).await;
    assert_eq!(t.code("ask", json!({ "chatId": id, "text": "x", "model": "openrouter::google/gemma-4-31b:free", "effort": "off" })).await, "model_missing");
}

#[tokio::test]
async fn strata_is_asked_for_a_level_the_model_has() {
    let t = Trial::new(&["strata"]).await;
    let all = t.call("sources", json!({})).await;
    let models = &source(&all, "strata")["models"];
    assert_eq!(models[0]["efforts"], json!(["off", "low", "high", "xhigh"]));
    assert_eq!(models[1]["efforts"], json!(["off", "low", "medium", "high"]));
    for (wanted, gets) in [("medium", "high"), ("xhigh", "xhigh"), ("off", "none")] {
        let v = t.call("ask", json!({ "text": format!("think {wanted}"), "model": QWEN, "effort": wanted })).await;
        t.done(v["chat"]["id"].as_str().unwrap()).await;
        let asked = t.world.state.questions("strata");
        let ours = asked.iter().find(|b| b["messages"].to_string().contains(&format!("think {wanted}"))).unwrap();
        assert_eq!(ours["reasoning_effort"], gets, "{wanted}");
    }
}

#[tokio::test]
async fn an_effort_the_model_refuses_is_left_out() {
    let t = Trial::new(&[]).await;
    t.connect_online().await;
    let v = t.call("ask", json!({ "text": "hi", "model": "openrouter::old/steady", "effort": "high" })).await;
    assert_eq!(t.done(v["chat"]["id"].as_str().unwrap()).await["body"], "You said: hi");
}

#[tokio::test]
async fn addresses_that_would_leak_are_refused() {
    let t = Trial::new(&[]).await;
    let c = |url: &str| json!({ "kind": "other", "name": "X", "url": url, "key": "k" });
    assert_eq!(t.code("connect", c("http://example.com/v1")).await, "unsafe_address");
    assert_eq!(t.code("connect", c("example.com")).await, "bad_address");
}

#[tokio::test]
async fn the_address_of_a_closed_app_is_never_given_to_another_server() {
    let world = World::new(&[]).await;
    let address = world.addresses.ollama.trim_start_matches("http://");
    assert!(tokio::net::TcpStream::connect(address).await.is_err());
    assert!(tokio::net::TcpListener::bind(address).await.is_err());
}

#[tokio::test]
async fn picture_choice_survives_refresh_and_restart_and_can_be_reset() {
    let mut t = Trial::new(&[]).await;
    let service = json!({"kind":"openrouter","name":"OpenRouter","url":format!("{}/v1",t.world.online),"key":KEY});
    let v = t.call("connect", service.clone()).await;
    let mut model = v["models"][0].clone();
    assert_eq!(model["vision"], true);
    for choice in [json!(false), json!(true), Value::Null] {
        model["visionOverride"] = choice.clone();
        t.call("choose_model", json!({"id":"openrouter","model":model,"on":true})).await;
        t.call("offered", json!({"id":"openrouter"})).await;
        drop(t.app);
        t.app = open(t.folder.path(), &t.world, &t.events);
        // The trial's key store lives in memory.
        t.call("connect", service.clone()).await;
        let sources = t.call("sources", json!({})).await;
        let saved = &source(&sources,"openrouter")["models"][0];
        assert_eq!(saved["visionOverride"], choice);
        assert_eq!(saved["vision"], choice != false);
    }
}

#[tokio::test]
async fn busy_after_a_tool_only_retries_the_continuation() {
    use std::sync::atomic::Ordering::SeqCst;
    let t = Trial::new(&[]).await;
    t.connect_online().await;
    t.world.state.busy_after_tool.store(2,SeqCst);
    let id = t.ask(None,"openrouter::google/gemma-4-31b:free",r#"Use: look_in_prometheus {"what":"projects","words":"Boat"}"#).await;
    let answer = t.done(&id).await;
    assert_eq!(answer["state"],"done");
    assert_eq!(t.world.state.busy_after_tool.load(SeqCst),0);
    assert_eq!(answer["steps"].as_array().unwrap().len(),1);
    assert_eq!(answer["steps"][0]["state"],"done");
    assert_eq!(t.world.state.questions("online").len(),2);
}

#[tokio::test]
async fn choose_a_native_model_and_get_a_cloud_answer() {
    use axum::{routing::{get,post}, Json};
    for (kind, listing, endpoint, reply) in [
        ("claude",json!({"data":[{"id":"claude-sonnet-4"}]}),"/messages",
            "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"Blue\"}}\n\ndata: {\"type\":\"message_stop\"}\n"),
        ("gemini",json!({"models":[{"name":"models/gemini-2.5-flash","supportedGenerationMethods":["generateContent"]}]}),"/models/gemini-2.5-flash:streamGenerateContent",
            "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"Blue\"}]},\"finishReason\":\"STOP\"}]}\n")
    ] {
        let t = Trial::new(&[]).await;
        let server = Router::new().route("/models",get(move || async { Json(listing) })).route(endpoint,post(move || async move { reply }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}",listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener,server).await.unwrap() });
        let result = t.call("connect",json!({"kind":kind,"name":kind,"url":url,"key":KEY})).await;
        let m = &result["models"][0];
        assert_eq!(m["vision"],true);
        assert_eq!(m["place"],"cloud");
        t.call("choose_model",json!({"id":kind,"model":m,"on":true})).await;
        let id = t.ask(None,m["key"].as_str().unwrap(),"What colour?").await;
        let answer = t.done(&id).await;
        assert_eq!(answer["body"],"Blue");
        assert!(answer["usage"]["creditNanos"].is_null());
        assert!(!answer.to_string().contains(KEY));
    }
}
