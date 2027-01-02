//! Strata (github.com/Niko1221/Strata). Two things can answer:
//! - its desktop app, which knows every installed model and can switch between them;
//! - its Terminal, which serves the one model it was started with.
//!
//! The desktop app's `/api/native` addresses are the ones its own window uses. They are not a promised
//! interface, so everything read from them is optional and a change there must end in a clear message.

use super::{efforts, launch, short_name, App, Look, Model, Route, GLANCE, LOADING};
use crate::problem::{Problem, Result};
use crate::wire::{http, Dialect};
use async_trait::async_trait;
use futures_util::stream::{FuturesOrdered, StreamExt};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub struct Strata {
    pub addresses: Vec<String>,
}

/// The levels each family really has, as Strata's own menu shows them (0.2.45, `app/host/server/effort-word.mjs` and
/// the file of each family). It does not tell them to other apps, and quietly takes another one for a level that a
/// model lacks. The start of a model's name comes first, then its levels, then the one above those that Max uses.
const LEVELS: &[(&[&str], &[&str], Option<&str>)] = &[
    (&["qwen4-35b"], &["off", "low", "high", "xhigh"], Some("xhigh")),
    // Mistral 5 Nano
    (&["nemochonk"], &["off", "low", "high"], Some("max")),
    // it always thinks
    (&["muse-glimmer", "glimmer"], &["low", "medium", "high", "xhigh"], Some("xhigh")),
    // any level only turns its thinking on
    (&["ling-3.2-air"], &["off", "high"], None),
    (&["hy4.1-flash"], &["off", "low", "high"], Some("max")),
    (&["hy4-flash"], &["off", "high"], Some("max")),
    (&["deepseek-v4.1-flash", "deepseek41", "inkling-2-mini"], &["off", "low", "medium", "high"], Some("max")),
];

/// `names` are what is known of the model, the surest first: its own name, then its family.
fn set_levels(m: &mut Model, names: &[Option<&str>]) {
    let family = names.iter().flatten().find_map(|n| {
        let n = n.to_lowercase();
        LEVELS.iter().find(|(starts, ..)| starts.iter().any(|s| n.starts_with(s)))
    });
    let (levels, top) = family.map_or((&["off", "low", "medium", "high"][..], None), |(_, levels, top)| (*levels, *top));
    // the smallest files of Hy4.1 come with a template that only knows on and off
    let id = m.id.to_lowercase();
    let two = id.starts_with("hy4.1-flash") && ["gsq-rco", "gsq_rco", "iq2_m", "iq3_xxs", "iq3_s", "iq4_xs"].iter().any(|w| id.contains(w));
    m.efforts = efforts(if two { &["off", "high"] } else { levels });
    m.top = top.filter(|_| !two).map(String::from);
}

enum Server {
    Desktop(String),
    Terminal(String),
}

impl Strata {
    async fn server(&self) -> Option<Server> {
        // Start probes together, but retain the configured priority if both services respond.
        // On success the remaining probes are dropped; no stale discovery or model state is cached.
        let mut probes: FuturesOrdered<_> = self.addresses.iter().map(|url| async move {
            let v = http::get(&format!("{url}/api/health"), None, GLANCE).await.ok()?;
            if v["service"] == "strata" {
                Some(Server::Terminal(url.clone()))
            } else if v["ok"] == true && v["uptimeSec"].is_number() {
                Some(Server::Desktop(url.clone()))
            } else {
                None
            }
        }).collect();
        while let Some(found) = probes.next().await {
            if found.is_some() { return found; }
        }
        None
    }

    fn program(&self) -> Option<PathBuf> {
        launch::installed_as("Strata", "strata-desktop.exe")
            .or_else(|| launch::find(&[r"%LOCALAPPDATA%\Strata\strata-desktop.exe", r"%LOCALAPPDATA%\Programs\Strata\strata-desktop.exe"]))
    }

    fn desktop_models(&self, state: &Value) -> Vec<Model> {
        let sizes: Vec<(&Value, &Value)> = list(state, "/catalog/families").iter().flat_map(|f| list(f, "/sizes").iter().map(move |s| (f, s))).collect();
        list(state, "/installed/models")
            .iter()
            .filter(|m| m["ready"] != false)
            .filter_map(|m| {
                let id = m["model"].as_str()?;
                let known = sizes.iter().find(|(_, s)| s["id"] == *id);
                let official = known.and_then(|(f, s)| Some(format!("{} {}", f["title"].as_str()?.trim_end_matches(" (Gyro)"), s["model"].as_str()?)));
                let own = m["display_name"].as_str().map(String::from);
                let running = list(state, "/instances").iter().find(|i| i["model"] == *id && i["status"] == "ready");
                let mut out = Model::local(self, id, &own.or(official).unwrap_or_else(|| short_name(m["model_name"].as_str().unwrap_or(id))));
                out.vision = running.map_or(known.is_some_and(|(_, s)| s["images"] == true), |i| i["vision"] == true);
                set_levels(&mut out, &[Some(id), m["base_family"].as_str(), known.and_then(|(f, _)| f["family"].as_str())]);
                out.memory = running.and_then(|i| i["context"].as_u64()).or(m["context"].as_u64()).filter(|n| *n > 0);
                out.loaded = running.is_some();
                Some(out)
            })
            .collect()
    }

    async fn terminal_models(&self, url: &str, key: Option<&str>) -> Result<Vec<Model>> {
        let v = http::get(&format!("{url}/v1/models"), key, GLANCE).await?;
        Ok(list(&v, "/data")
            .iter()
            .filter_map(|m| {
                let mut out = Model::local(self, m["id"].as_str()?, &short_name(m["id"].as_str()?));
                out.vision = list(m, "/architecture/input_modalities").iter().any(|x| x == "image");
                set_levels(&mut out, &[m["id"].as_str()]);
                out.memory = ["/context_length", "/meta/n_ctx", "/max_model_len"].iter().find_map(|p| m.pointer(p)?.as_u64());
                out.loaded = m.pointer("/status/value").is_none_or(|s| s != "unloaded");
                Some(out)
            })
            .collect())
    }

    async fn load(&self, url: &str, id: &str) -> Result<Value> {
        let job = http::post(&format!("{url}/api/native/operations"), None, &json!({ "kind": "load", "args": { "model": id } }), GLANCE * 4)
            .await
            .map_err(|p| if p.code == "unreachable" { p } else { Problem { code: "load_failed".into(), ..p } })?;
        let started = Instant::now();
        while started.elapsed() < LOADING {
            tokio::time::sleep(Duration::from_millis(700)).await;
            let state = http::get(&format!("{url}/api/native"), None, GLANCE * 4).await?;
            let instance = list(&state, "/instances").iter().find(|i| i["model"] == *id);
            if let Some(i) = instance.filter(|i| i["status"] == "ready") {
                return Ok(i.clone());
            }
            let ended = list(&state, "/jobs").iter().find(|j| j["id"] == job["id"] && j["state"] != "running" && j["state"] != "done");
            let failed = instance.filter(|i| i["status"] == "error").or(ended);
            if let Some(f) = failed {
                let said = f["error"].as_str().or(f["summary"].as_str()).unwrap_or_default();
                return Err(Problem::new("load_failed").detail(said));
            }
        }
        Err(Problem::new("timed_out"))
    }
}

fn list<'a>(v: &'a Value, path: &str) -> &'a [Value] {
    v.pointer(path).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

#[async_trait]
impl App for Strata {
    fn id(&self) -> &'static str {
        "strata"
    }
    fn name(&self) -> &'static str {
        "Strata"
    }

    async fn look(&self, key: Option<&str>) -> Look {
        let models = match self.server().await {
            None => return Look { installed: self.program().is_some(), ..Look::default() },
            Some(Server::Terminal(url)) => self.terminal_models(&url, key).await,
            Some(Server::Desktop(url)) => match http::get(&format!("{url}/api/native"), None, GLANCE * 4).await {
                // it says so when a key was set in Strata, and then wants it for every answer
                Ok(state) => http::get(&format!("{url}/v1/models"), key, GLANCE).await.map(|_| self.desktop_models(&state)),
                Err(p) => Err(p),
            },
        };
        let (models, problem) = match models {
            Ok(m) => (m, None),
            Err(p) => (vec![], Some(p)),
        };
        // Strata's own advice for a 12 GB card is one request at a time
        Look { running: true, installed: true, problem, models, at_once: 1 }
    }

    fn start(&self) -> Result<()> {
        launch::open(&self.program().ok_or_else(|| Problem::new("not_installed"))?, &[])
    }

    async fn prepare(&self, model: &Model, key: Option<&str>) -> Result<Route> {
        let route = |url: &str, id: &str, memory: Option<u64>| Route { dialect: Dialect::OpenAi, url: format!("{url}/v1"), model: id.into(), memory, ask_memory: None };
        match self.server().await.ok_or_else(|| Problem::new("not_running"))? {
            Server::Terminal(url) => {
                let models = self.terminal_models(&url, key).await?;
                let m = models.iter().find(|m| m.id == model.id).ok_or_else(|| Problem::new("switch_by_hand"))?;
                Ok(route(&url, &m.id, m.memory))
            }
            Server::Desktop(url) => {
                let state = http::get(&format!("{url}/api/native"), None, GLANCE * 4).await?;
                let ready = list(&state, "/instances").iter().find(|i| i["model"] == *model.id && i["status"] == "ready").cloned();
                let i = match ready {
                    Some(i) => i,
                    None => self.load(&url, &model.id).await?,
                };
                Ok(route(&url, i["apiModelId"].as_str().unwrap_or(&model.id), i["context"].as_u64().filter(|n| *n > 0).or(model.memory)))
            }
        }
    }

    async fn free(&self, key: Option<&str>) -> Result<()> {
        match self.server().await.ok_or_else(|| Problem::new("not_running"))? {
            Server::Terminal(url) => {
                http::post(&format!("{url}/v1/unload"), key, &json!({}), Duration::from_secs(60)).await?;
            }
            Server::Desktop(url) => {
                let state = http::get(&format!("{url}/api/native"), None, GLANCE * 4).await?;
                for i in list(&state, "/instances") {
                    if let Some(id) = i["id"].as_str() {
                        http::post(&format!("{url}/api/native/instances/{id}/unload"), None, &json!({}), Duration::from_secs(60)).await?;
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn levels(id: &str, family: Option<&str>) -> (String, Option<String>) {
        let mut m = Model::local(&Strata { addresses: vec![] }, id, id);
        set_levels(&mut m, &[Some(id), family]);
        (m.efforts.join(" "), m.top)
    }

    #[tokio::test]
    async fn concurrent_health_probes_keep_address_priority_and_fall_back() {
        use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::TcpListener, sync::oneshot};
        async fn request(socket: &mut tokio::net::TcpStream) {
            let mut head = Vec::new();
            let mut chunk = [0; 512];
            while !head.ends_with(b"\r\n\r\n") {
                let n = socket.read(&mut chunk).await.unwrap();
                assert!(n > 0 && head.len() + n <= 8192);
                head.extend_from_slice(&chunk[..n]);
            }
        }
        for valid_first in [true, false] {
            let first = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let second = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addresses = vec![format!("http://{}", first.local_addr().unwrap()), format!("http://{}", second.local_addr().unwrap())];
            let (send, other_started) = oneshot::channel();
            let reply = async |socket: &mut tokio::net::TcpStream, body: &str| {
                let wire = format!("HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}", body.len());
                socket.write_all(wire.as_bytes()).await.unwrap();
            };
            tokio::spawn(async move {
                let (mut socket, _) = first.accept().await.unwrap();
                request(&mut socket).await;
                // This reply depends on the second probe starting, so purely sequential probing fails.
                other_started.await.unwrap();
                reply(&mut socket, if valid_first { r#"{"ok":true,"uptimeSec":1}"# } else { "{}" }).await;
            });
            tokio::spawn(async move {
                let (mut socket, _) = second.accept().await.unwrap();
                request(&mut socket).await;
                reply(&mut socket, r#"{"service":"strata"}"#).await;
                send.send(()).unwrap();
            });
            let app = Strata { addresses: addresses.clone() };
            match app.server().await.unwrap() {
                Server::Desktop(url) => assert!(valid_first && url == addresses[0]),
                Server::Terminal(url) => assert!(!valid_first && url == addresses[1]),
            }
        }
    }

    #[test]
    fn each_family_has_its_own_levels() {
        for (id, family, has, top) in [
            ("qwen4-35b-a3b-compact", None, "off low high xhigh", Some("xhigh")),
            // the person's own file is known by the family it is built on
            ("my-own-qwen", Some("qwen4-35b-a3b"), "off low high xhigh", Some("xhigh")),
            ("NemoChonk-Ultra", None, "off low high", Some("max")),
            ("glimmer-q4", None, "low medium high xhigh", Some("xhigh")),
            ("ling-3.2-air-sq-96", None, "off high", None),
            ("hy4.1-flash-q4_k_m", Some("hy4-flash"), "off low high", Some("max")),
            ("hy4.1-flash-iq2_m", Some("hy4-flash"), "off high", None),
            ("hy4-flash-sq-64", Some("hy4-flash"), "off high", Some("max")),
            ("inkling-2-mini-sq-20", None, "off low medium high", Some("max")),
            ("something-new", None, "off low medium high", None),
        ] {
            assert_eq!(levels(id, family), (has.to_string(), top.map(String::from)), "{id}");
        }
    }
}
