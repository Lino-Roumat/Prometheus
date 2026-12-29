//! How far a model can think, in every app and service, and what it is then asked for.

mod common;
use axum::routing::{get, post};
use axum::{Json, Router};
use common::*;
use prometheus_trial::sim::{LookUp, World, KEY};
use serde_json::{json, Value};
use std::sync::Arc;

/// Connects a service and chooses all its models. Returns what each can do, as "id: levels".
async fn connect(t: &Trial, kind: &str, path: &str) -> (String, Vec<String>) {
    let v = t.call("connect", json!({ "kind": kind, "name": kind, "url": format!("{}/{path}/v1", t.world.online), "key": KEY })).await;
    let id = v["id"].as_str().unwrap().to_string();
    for m in v["models"].as_array().unwrap() {
        t.call("choose_model", json!({ "id": id, "model": m, "on": true })).await;
    }
    (id.clone(), levels(t, &id).await)
}

async fn levels(t: &Trial, source: &str) -> Vec<String> {
    let all = t.call("sources", json!({})).await;
    let models = all.as_array().unwrap().iter().find(|s| s["id"] == source).unwrap()["models"].clone();
    let one = |m: &Value| format!("{}: {}", m["id"].as_str().unwrap(), m["efforts"].as_array().unwrap().iter().map(|e| e.as_str().unwrap()).collect::<Vec<_>>().join(" "));
    models.as_array().unwrap().iter().map(one).collect()
}

/// Asks with this level and returns the answer, and what the server got.
async fn ask(t: &Trial, app: &str, model: &str, effort: &str, text: &str) -> (Value, Vec<Value>) {
    let before = t.world.state.questions(app).len();
    let v = t.call("ask", json!({ "text": text, "model": model, "effort": effort })).await;
    let m = t.done(v["chat"]["id"].as_str().unwrap()).await;
    (m, t.world.state.questions(app).split_off(before))
}

#[tokio::test]
async fn vllm_shows_what_each_model_can_do() {
    let t = Trial::new(&[]).await;
    let (id, can) = connect(&t, "other", "vllm").await;
    assert_eq!(can, ["Qwen/Qwen4-32B: off low high xhigh", "google/gemma-4-31b-it: off on", "meta/plain-8b: ", "my-words: off low high xhigh"]);

    let qwen = format!("{id}::Qwen/Qwen4-32B");
    for (wanted, thinks, gets) in [("off", false, json!("none")), ("medium", true, json!("high")), ("xhigh", true, json!("xhigh"))] {
        let (m, asked) = ask(&t, "vllm", &qwen, wanted, "hi").await;
        assert_eq!((&asked[0]["chat_template_kwargs"]["enable_thinking"], &asked[0]["reasoning_effort"]), (&json!(thinks), &gets), "{wanted}");
        assert_eq!(m["thinking"].as_str().unwrap().is_empty(), !thinks, "{wanted}");
    }
    // Max asks itself small questions too
    let (_, asked) = ask(&t, "vllm", &qwen, "max", "hi").await;
    assert!(asked.iter().any(|b| b["reasoning_effort"] == "xhigh"));
    let (m, asked) = ask(&t, "vllm", &format!("{id}::google/gemma-4-31b-it"), "low", "hi").await;
    assert_eq!((&asked[0]["chat_template_kwargs"], asked[0].get("reasoning_effort")), (&json!({ "enable_thinking": true }), None));
    assert_ne!(m["thinking"], "");
    let (_, asked) = ask(&t, "vllm", &format!("{id}::meta/plain-8b"), "high", "hi").await;
    assert!(asked[0].get("chat_template_kwargs").is_none() && asked[0].get("reasoning_effort").is_none());
}

#[tokio::test]
async fn openai_thinks_and_uses_tools_in_one_answer() {
    let t = Trial::with(&[], vec![Arc::new(LookUp::default())]).await;
    let (id, can) = connect(&t, "openai", "openai").await;
    assert_eq!(can, ["gpt-4.1: ", "gpt-6-sol: off low medium high xhigh", "gpt-6.1-sol: low medium high xhigh"]);

    let words = r#"Use: look_up {"word":"tides"} + look_up {"word":"moon"} then look_up {"word":"sun"}"#;
    let (m, asked) = ask(&t, "openai", &format!("{id}::gpt-6-sol"), "xhigh", words).await;
    assert_eq!(m["body"], "Let me look. \n\nLet me look. \n\nI found: all about tides all about moon all about sun ", "{m}");
    assert_eq!(asked.len(), 3);
    assert_eq!((&asked[0]["reasoning"], &asked[0]["store"], &asked[0]["tools"][0]["name"]), (&json!({ "effort": "xhigh", "summary": "auto" }), &json!(false), &json!("look_up")));
    assert!(m["usage"]["output"] == 180, "{m}");

    // without thinking, a call stands alone
    let (m, asked) = ask(&t, "openai", &format!("{id}::gpt-6-sol"), "off", words).await;
    assert_eq!((m["state"].as_str(), &asked[2]["reasoning"]), (Some("done"), &json!({ "effort": "none" })), "{m}");

    // an account that may not see summaries keeps the level
    let (m, asked) = ask(&t, "openai", &format!("{id}::gpt-6.1-sol"), "off", "hi").await;
    assert_eq!((m["body"].as_str(), &asked[0]["reasoning"]), (Some("You said: hi"), &json!({ "effort": "low" })), "{m}");

    // the ones that don't think are asked in the common way
    let (m, asked) = ask(&t, "openai", &format!("{id}::gpt-4.1"), "high", "hi").await;
    assert!(m["body"] == "You said: hi" && asked[0].get("input").is_none() && asked[0].get("reasoning_effort").is_none(), "{m}");
    let (m, _) = ask(&t, "openai", &format!("{id}::gpt-6-sol"), "low", "toolong").await;
    assert_eq!(m["state"], "done", "{m}");
    assert_eq!(m["problem"]["code"], "cut_short", "{m}");
}

#[tokio::test]
async fn a_model_chosen_before_gets_the_levels_known_now() {
    let t = Trial::new(&[]).await;
    let (id, _) = connect(&t, "other", "vllm").await;
    let offered = t.call("offered", json!({ "id": id })).await;
    let mut old = offered.as_array().unwrap().iter().find(|m| m["id"] == "Qwen/Qwen4-32B").unwrap().clone();
    // as an earlier version saved it
    old["efforts"] = json!([]);
    old.as_object_mut().unwrap().remove("vllm");
    t.call("choose_model", json!({ "id": id, "model": old, "on": true })).await;
    assert_eq!(levels(&t, &id).await[0], "Qwen/Qwen4-32B: ");
    t.call("offered", json!({ "id": id })).await;
    assert_eq!(levels(&t, &id).await[0], "Qwen/Qwen4-32B: off low high xhigh");

    let (id, _) = connect(&t, "openai", "openai").await;
    let mut old = t.call("offered", json!({ "id": id })).await[1].clone();
    old["efforts"] = json!(["low", "medium", "high"]);
    t.call("choose_model", json!({ "id": id, "model": old, "on": true })).await;
    assert_eq!(levels(&t, &id).await[1], "gpt-6-sol: off low medium high xhigh");
}

async fn serve(routes: Router) -> String {
    let on = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", on.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(on, routes).await.unwrap() });
    url
}

/// What Ollama, LM Studio and llama.cpp say about a model, and what is offered.
#[tokio::test]
async fn apps_on_this_pc_say_it_themselves() {
    let ollama = |values: Value| async move {
        let show = json!({ "capabilities": ["completion", "thinking"], "thinking": { "values": values } });
        serve(Router::new().route("/api/tags", get(|| async { Json(json!({ "models": [{ "name": "m" }] })) })).route("/api/show", post(move || async { Json(show) }))).await
    };
    let lmstudio = |values: Value| async move {
        let list = json!({ "models": [{ "type": "llm", "key": "m", "loaded_instances": [], "capabilities": { "reasoning": { "allowed_options": values, "default": "on" } } }] });
        serve(Router::new().route("/api/v1/models", get(move || async { Json(list) }))).await
    };
    let llamacpp = |values: Value| async move {
        let props = json!({ "chat_template": "", "chat_template_caps": { "reasoning_effort_levels": values } });
        serve(Router::new().route("/v1/models", get(|| async { Json(json!({ "data": [{ "id": "m", "owned_by": "llamacpp" }] })) })).route("/props", get(move || async { Json(props) }))).await
    };
    for (app, values, offers, most) in [
        ("ollama", json!([false, true]), "off on", "on"),
        ("ollama", json!([false, "low", "high", "max"]), "off low high", "max"),
        ("ollama", json!([false]), "", ""),
        ("ollama", json!([true]), "", ""),
        ("ollama", json!([]), "off on", "on"),
        ("lmstudio", json!(["off", "on"]), "off on", "on"),
        ("lmstudio", json!(["low", "medium", "high"]), "low medium high", "high"),
        ("llamacpp", json!(["low", "high", "max"]), "off low high", "max"),
        ("llamacpp", json!([]), "", ""),
    ] {
        let mut world = World::new(&[]).await;
        match app {
            "ollama" => world.addresses.ollama = ollama(values.clone()).await,
            "lmstudio" => world.addresses.lmstudio = lmstudio(values.clone()).await,
            _ => world.addresses.llamacpp = llamacpp(values.clone()).await,
        }
        let folder = tempfile::tempdir().unwrap();
        let all = open(folder.path(), &world, &Default::default()).call("sources", json!({})).await.unwrap();
        let m = &all[0]["models"][0];
        let got: Vec<&str> = m["efforts"].as_array().unwrap().iter().map(|e| e.as_str().unwrap()).collect();
        assert_eq!(got.join(" "), offers, "{app} {values}");
        // Max is asked for by the model as it was remembered
        let model: prometheus_core::models::Model = serde_json::from_value(m.clone()).unwrap();
        assert_eq!(model.effort("max").unwrap_or_default(), most, "{app} {values}");
    }
}
