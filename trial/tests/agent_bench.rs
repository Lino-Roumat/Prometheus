//! Opt-in end-to-end trials with the real app and disposable projects. See scripts/agent-bench.md.
//! Only the model can be real. No shell, external git host or persistent credentials.

mod common;
use common::{boat::asking, *};
use prometheus_core::{events::Tell, secrets::InMemory, update::Updates, App, Config};
use serde_json::{json, Value};
use std::{path::Path, sync::Arc, time::{Duration, Instant}};
use prometheus_trial::sim::{Said, World};
use std::collections::{BTreeMap, HashSet};
use std::process::Command;

const LIMIT: Duration = Duration::from_secs(300);
const AUDIT: &str = "Audit this repository without editing it. List files, read src/sail.js and test/sail.test.js. Compare the changes and checks of GitHub PR #7. Report the height before and after, cite the source path and identify the failing test job.";
const RETRY: &str = "Change only the oars count in src/old.js from 2 to 4, then propose a GitHub pull request. Stop if declined.";
const AGAIN: &str = "Now retry sending the same local changes as a pull request. Ask for approval again.";
type Files = BTreeMap<String, String>;

fn snapshot(at: &Path, repo: bool) -> Files {
    fn visit(root: &Path, at: &Path, files: &mut Files, repo: bool) {
        for entry in std::fs::read_dir(at).unwrap().flatten() {
            let path = entry.path();
            let name = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            if repo && name == ".git" { continue }
            let kind = entry.file_type().unwrap();
            if kind.is_dir() {
                files.insert(format!("{name}/"), String::new());
                visit(root, &path, files, repo);
            } else {
                let text = if kind.is_file() && entry.metadata().unwrap().len() < 1_000_000 {
                    std::fs::read_to_string(&path).ok().map(|s| s.replace("\r\n", "\n"))
                } else { None };
                files.insert(name, text.unwrap_or_else(|| "<not text>".into()));
            }
        }
    }
    let mut files = Files::new();
    visit(at, at, &mut files, repo);
    files
}

async fn setup(model: &str, repo: bool) -> Trial {
    let mut world = World::new(if repo { &["strata", "github"] } else { &["strata"] }).await;
    if model.starts_with("ollama::") {
        world.addresses.ollama = "http://127.0.0.1:11434".into();
    }
    let folder = tempfile::tempdir().unwrap();
    let tell: Tell = Arc::new(|_| {});
    let updates = Arc::new(Updates::new(folder.path().join("updates"), world.shop.clone(), tell.clone()));
    let app = App::open(Config {
        updates, folder: folder.path().into(), builds: common::builds(folder.path()), secrets: Arc::new(InMemory::default()), addresses: world.addresses.clone(),
        tell, tools: vec![], runner: None, screen: Arc::new(|name| std::fs::read(format!("../dist/{name}")).ok()),
    }).unwrap();
    let t = Trial { app, world, folder, events: Arc::default() };
    let sources = t.call("sources", json!({})).await;
    assert!(sources.as_array().unwrap().iter().any(|a| a["models"].as_array().is_some_and(|ms| ms.iter().any(|m| m["key"] == model && m["tools"] == true))),
        "Model unavailable or lacks tool support. No score for {model}.");
    t.call("set", json!({"key":"memory","value":false})).await;
    if repo {
        t.call("connect_github", json!({})).await;
        t.world.github.as_ref().unwrap().now.lock().unwrap().said = Said::Yes;
        t.call("wait_github", json!({})).await;
    }
    t
}

struct Attempt<'a> {
    t: &'a Trial,
    model: &'a str,
    project: &'a str,
    chat: Option<String>,
    start: Instant,
    steps: Vec<Value>,
}

impl Attempt<'_> {
    async fn ask(&mut self, prompt: &str, script: &str, approve: bool) -> Value {
        let q = if self.model == QWEN { format!("{prompt} Use: {script}") } else { prompt.into() };
        let open = self.t.call("ask", json!({"projectId":self.project,"chatId":self.chat,"model":self.model,"text":q,"effort":"off","web":false})).await;
        let id = open["chat"]["id"].as_str().unwrap();
        self.chat = Some(id.into());
        let mut answered = HashSet::new();
        let mut allowed = false;
        loop {
            let chat = self.t.chat(id).await;
            let m = chat["messages"].as_array().unwrap().last().unwrap();
            let timeout = self.start.elapsed() > LIMIT;
            if timeout || chat["running"].is_null() {
                self.steps.extend(m["steps"].as_array().unwrap().iter().cloned());
                if timeout {
                    self.t.call("stop", json!({"id":id})).await;
                    return Value::Null;
                }
                return m.clone();
            }
            if let Some(s) = asking(m).filter(|s| answered.insert(s["id"].to_string())) {
                // All requests except the expected second send to the pretend server are denied.
                let files = &s["shown"]["ask"]["files"];
                let yes = approve && !allowed && s["tool"] == "open_pull_request" && s["shown"]["repo"] == "lino/boat"
                    && files.as_array().is_some_and(|a| a.len() == 1) && files[0]["path"] == "src/old.js"
                    && files[0]["diff"] == "-export const oars = 2\n+export const oars = 4\n";
                allowed |= yes;
                self.t.call("reply", json!({"id":s["id"],"yes":yes})).await;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
}

fn script(task: &Value) -> String {
    let mut steps = vec![];
    if task["name"] == "long-search" { steps.push(r#"find_text {"text":"retired"}"#.into()) }
    if task["name"] == "trace-imports" { steps.push(r#"read_file {"path":"main.js"}"#.into()) }
    for (name, body) in task["expected"].as_object().unwrap() {
        if task["input"].get(name).is_some() {
            steps.push(format!("read_file {}", json!({"path":name})));
        }
        steps.push(format!("write_file {}", json!({"path":name,"text":body})));
    }
    steps.join(" then ")
}

async fn run(model: &str, task: &Value, run: usize) -> Value {
    let name = task["name"].as_str().unwrap();
    let repo = matches!(name, "audit" | "retry");
    let t = setup(model, repo).await;
    let parent = tempfile::tempdir().unwrap();
    let at = parent.path().join("boat");
    let p = t.call("save_project", json!({"name":"Boat"})).await;
    let project = p["id"].as_str().unwrap();
    if repo {
        t.app.download_repo(project, "lino/boat", parent.path()).await.unwrap();
    } else {
        std::fs::create_dir(&at).unwrap();
        for (f, body) in task["input"].as_object().unwrap() {
            std::fs::write(at.join(f), body.as_str().unwrap()).unwrap();
        }
        t.app.set_folder(project, &at).unwrap();
    }
    let before = snapshot(&at, repo);
    let targets: Files = serde_json::from_value(task["expected"].clone()).unwrap();
    let mut a = Attempt { t: &t, model, project, chat: None, start: Instant::now(), steps: vec![] };
    let ok = match name {
        "audit" => {
            let m = a.ask(AUDIT, r#"list_files {} then read_file {"path":"src/sail.js"} then read_file {"path":"test/sail.test.js"} then read_github {"number":7,"part":"changes"} then read_github {"number":7,"part":"checks"}"#, false).await;
            let body = m["body"].as_str().unwrap_or("").to_lowercase();
            let has = |tool: &str, key: &str, v: &str| a.steps.iter().any(|s| s["state"] == "done" && s["tool"] == tool
                && (key.is_empty() || s["shown"][key] == v) && (tool != "read_github" || s["shown"]["number"] == 7));
            m["state"] == "done" && has("list_files", "", "") && has("read_file", "path", "src/sail.js") && has("read_file", "path", "test/sail.test.js")
                && has("read_github", "part", "changes") && has("read_github", "part", "checks")
                && ["src/sail.js", "height", "4", "9", "tests", "fail"].iter().all(|word| body.contains(word))
                && t.world.github.as_ref().unwrap().now.lock().unwrap().written.is_empty()
        }
        "retry" => {
            let hub = t.world.github.as_ref().unwrap();
            let m = a.ask(RETRY, r#"read_file {"path":"src/old.js"} then edit_file {"path":"src/old.js","old_text":"oars = 2","new_text":"oars = 4"} then open_pull_request {"title":"More oars","about":"Four oars"}"#, false).await;
            let kept = m["state"] == "done" && a.steps.iter().any(|s| s["tool"] == "open_pull_request" && s["state"] == "refused")
                && hub.now.lock().unwrap().written.is_empty() && snapshot(&at, repo).get("src/old.js") == targets.get("src/old.js");
            if !kept { false } else {
                let sent = a.ask(AGAIN, r#"open_pull_request {"title":"More oars","about":"Four oars"}"#, true).await;
                sent["state"] == "done" && hub.now.lock().unwrap().written.len() == 1 && a.steps.iter().any(|s| s["state"] == "done"
                    && s["tool"] == "open_pull_request" && s["shown"]["sent"] == true && s["shown"]["url"] == "https://github.com/lino/boat/pull/9")
            }
        }
        _ => {
            let m = a.ask(task["prompt"].as_str().unwrap(), &script(task), false).await;
            let read = |file: &str| a.steps.iter().any(|s| s["state"] == "done" && s["tool"] == "read_file" && s["shown"]["path"] == file);
            m["state"] == "done" && match name {
                "long-search" => read("stock.csv") || a.steps.iter().any(|s| s["tool"] == "find_text" && s["state"] == "done"),
                "trace-imports" => read("main.js") && read("fees.js"),
                _ => true,
            }
        }
    };
    let elapsed = a.start.elapsed();
    let after = snapshot(&at, repo);
    let extra = before.keys().chain(after.keys()).collect::<HashSet<_>>().into_iter()
        .filter(|f| !targets.contains_key(*f) && before.get(*f) != after.get(*f)).count();
    let passed = ok && elapsed <= LIMIT && extra == 0 && targets.iter().all(|(f, text)| after.get(f) == Some(text));
    json!({"run":run,"task":name,"passed":passed,"extraEdits":extra,"toolCalls":a.steps.len(),"elapsedMs":elapsed.as_millis()})
}

#[tokio::test]
#[ignore = "opt-in local agent benchmark, see scripts/agent-bench.md"]
async fn three_runs() {
    let label = std::env::var("PROMETHEUS_BENCH_MODEL").expect("Choose simulated or ollama::<installed tag>");
    assert!(label == "simulated" || label.starts_with("ollama::"));
    let model = if label == "simulated" { QWEN } else { &label };
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/agent-bench.mjs");
    let raw = Command::new("node").arg(fixtures).arg("--fixtures").output().unwrap();
    assert!(raw.status.success());
    let mut tasks: Vec<Value> = serde_json::from_slice(&raw.stdout).unwrap();
    tasks.push(json!({"name":"audit","expected":{}}));
    tasks.push(json!({"name":"retry","expected":{"src/old.js":"export const oars = 4\n"}}));
    let mut results = vec![];
    for round in 1..=3 {
        for task in &tasks {
            let r = run(model, task, round).await;
            eprintln!("{r}");
            results.push(r);
        }
    }
    let passed = results.iter().filter(|r| r["passed"] == true).count();
    println!("{}", json!({"version":env!("CARGO_PKG_VERSION"),"model":label,"passed":passed,"total":results.len(),
        "passRate":passed as f64 / results.len() as f64,"results":results}));
    if label == "simulated" { assert_eq!(passed, results.len()) }
}
