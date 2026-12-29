//! LM Studio. Its server is off until started, in LM Studio's Developer tab or with its `lms` command.

use super::{known_efforts, launch, or_no_room, short_name, top_effort, App, Look, Model, Route, GLANCE, LOADING, LOCAL_MEMORY};
use crate::problem::{Problem, Result};
use crate::wire::{http, Dialect};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

pub struct LmStudio {
    url: String,
    /// What was asked for each model loaded from here, and what it got. LM Studio may give another size than it was
    /// asked for, and then asking again with every question would only load it again and again.
    given: Mutex<HashMap<String, (u64, Option<u64>)>>,
}

/// How much a loaded model holds.
fn holds(instance: &Value) -> Option<u64> {
    instance.pointer("/config/context_length").and_then(Value::as_u64)
}

impl LmStudio {
    pub fn new(url: String) -> LmStudio {
        LmStudio { url, given: Mutex::default() }
    }

    /// A loaded model that has the size the person wants. Any does when they did not choose.
    fn fitting<'a>(&self, m: &'a Value, wanted: Option<u64>) -> Option<&'a Value> {
        let given = self.given.lock().unwrap();
        m["loaded_instances"].as_array()?.iter().find(|i| {
            let has = holds(i);
            wanted.is_none_or(|n| has.is_none_or(|h| h == n) || i["id"].as_str().and_then(|id| given.get(id)) == Some(&(n, has)))
        })
    }

    fn program(&self) -> Option<PathBuf> {
        launch::find(&[r"%USERPROFILE%\.lmstudio\bin\lms.exe", r"%USERPROFILE%\.cache\lm-studio\bin\lms.exe"]).or_else(|| launch::on_path("lms"))
    }

    async fn list(&self, key: Option<&str>) -> Result<Vec<Value>> {
        let v = http::get(&format!("{}/api/v1/models", self.url), key, GLANCE).await?;
        let models = v["models"].as_array().cloned().ok_or_else(|| Problem::new("not_a_model_server"))?;
        Ok(models.into_iter().filter(|m| m["type"] == "llm").collect())
    }

    fn describe(&self, m: &Value) -> Option<Model> {
        let id = m["key"].as_str()?;
        let mut out = Model::local(self, id, m["display_name"].as_str().unwrap_or(&short_name(id)));
        out.most = m["max_context_length"].as_u64();
        out.vision = m.pointer("/capabilities/vision") == Some(&Value::Bool(true));
        out.tools = m.pointer("/capabilities/trained_for_tool_use") != Some(&Value::Bool(false));
        let levels: Vec<&str> = m.pointer("/capabilities/reasoning/allowed_options").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
        out.top = top_effort(levels.iter().copied());
        out.efforts = known_efforts(levels);
        out.memory = m.pointer("/loaded_instances/0").and_then(holds).or(Some(out.most.unwrap_or(LOCAL_MEMORY).min(LOCAL_MEMORY)));
        out.loaded = m.pointer("/loaded_instances/0").is_some();
        Some(out)
    }

    async fn unload(&self, models: &[Value], key: Option<&str>) -> Result<()> {
        for i in models.iter().flat_map(|m| m["loaded_instances"].as_array().into_iter().flatten()) {
            http::post(&format!("{}/api/v1/models/unload", self.url), key, &json!({ "instance_id": i["id"] }), Duration::from_secs(60)).await?;
        }
        Ok(())
    }
}

#[async_trait]
impl App for LmStudio {
    fn id(&self) -> &'static str {
        "lmstudio"
    }
    fn name(&self) -> &'static str {
        "LM Studio"
    }

    async fn look(&self, key: Option<&str>) -> Look {
        match self.list(key).await {
            Ok(models) => {
                let at_once = models.iter().filter_map(|m| m.pointer("/loaded_instances/0/config/parallel")?.as_u64()).min().unwrap_or(1);
                Look { running: true, installed: true, problem: None, models: models.iter().filter_map(|m| self.describe(m)).collect(), at_once: at_once.max(1) as usize }
            }
            Err(p) if p.code == "unreachable" => Look { installed: self.program().is_some(), ..Look::default() },
            Err(p) => Look::trouble(p, self.program().is_some()),
        }
    }

    fn start(&self) -> Result<()> {
        launch::open(&self.program().ok_or_else(|| Problem::new("not_installed"))?, &["server", "start"])
    }

    async fn prepare(&self, model: &Model, key: Option<&str>) -> Result<Route> {
        let models = self.list(key).await.map_err(|p| if p.code == "unreachable" { Problem::new("not_running") } else { p })?;
        let m = models.iter().find(|m| m["key"] == *model.id).ok_or_else(|| Problem::new("model_missing"))?;
        let on = self.fitting(m, model.wanted);
        let mut name = on.and_then(|i| i["id"].as_str()).map(String::from);
        let mut memory = on.and_then(holds).or(model.memory);
        if name.is_none() {
            // two large models rarely fit together, so switching gives back the first one's memory. The size of a
            // loaded model can't be changed either
            self.unload(&models, key).await?;
            let body = json!({ "model": model.id, "context_length": model.memory });
            let v = http::post(&format!("{}/api/v1/models/load", self.url), key, &body, LOADING).await.map_err(|p| or_no_room(Problem { code: "load_failed".into(), ..p }))?;
            name = v["instance_id"].as_str().map(String::from);
            // what it really got, which decides how much of a chat is sent
            let now = self.list(key).await.unwrap_or_default();
            let got = now.iter().flat_map(|m| m["loaded_instances"].as_array().into_iter().flatten()).find(|i| i["id"].as_str() == name.as_deref()).and_then(holds);
            memory = got.or(memory);
            if let (Some(id), Some(asked)) = (&name, model.memory) {
                self.given.lock().unwrap().insert(id.clone(), (asked, got));
            }
        }
        Ok(Route { dialect: Dialect::OpenAi, url: format!("{}/v1", self.url), model: name.unwrap_or_else(|| model.id.clone()), memory, ask_memory: None })
    }

    async fn free(&self, key: Option<&str>) -> Result<()> {
        self.unload(&self.list(key).await?, key).await
    }
}
