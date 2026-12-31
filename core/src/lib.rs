//! Prometheus without its screen. See ARCHITECTURE.md for how the parts fit together.

pub mod agent;
pub mod backup;
mod build;
mod calls;
mod cards;
mod chat;
mod creations;
pub mod events;
mod eyes;
mod export;
mod files;
mod inside;
mod links;
mod plan;
pub mod github;
pub mod models;
pub mod preview;
pub mod problem;
mod questions;
mod screens;
pub mod secrets;
mod skills;
mod store;
mod web;
mod threads;
pub mod tools;
pub mod update;
mod wire;

use events::Tell;
use models::{Addresses, Hub};
use problem::{Problem, Result};
use secrets::Secrets;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use store::Store;

pub struct Config {
    /// Where chats and copies are kept.
    pub folder: PathBuf,
    /// Where it makes a folder for each game or app that is built in a chat, such as "Documents/Prometheus".
    pub builds: PathBuf,
    pub secrets: Arc<dyn Secrets>,
    pub addresses: Addresses,
    pub tell: Tell,
    /// Tools for every model that can use them, besides the ones built in.
    pub tools: tools::Tools,
    /// Runs programs for the coding agent. Without it, the agent only works with files.
    pub runner: Option<Arc<dyn agent::runner::Runner>>,
    /// Finds a file of the interface, such as a library that goes into a project with a game.
    pub screen: agent::pieces::ScreenFile,
    /// New versions of the app. It is there before the core, because one that is ready goes in first.
    pub updates: Arc<update::Updates>,
}

pub struct App {
    store: Arc<Store>,
    hub: Arc<Hub>,
    web: Arc<web::Web>,
    answers: chat::Answers,
    agent: Arc<agent::Agent>,
    github: Arc<github::GitHub>,
    copies_dir: PathBuf,
    checked: Arc<backup::Checked>,
    external: Arc<backup::External>,
    /// Something to tell the person at start, such as data brought back from a copy.
    notice: Option<Problem>,
    /// The last thing deleted on the Memory page, to put it back when asked.
    deleted_facts: Mutex<Vec<store::Memory>>,
    skills: skills::Skills,
}

impl App {
    /// Opens the saved data and starts the daily copies. Needs a running tokio runtime.
    pub fn open(c: Config) -> Result<App> {
        std::fs::create_dir_all(&c.folder)?;
        let copies_dir = c.folder.join("copies");
        let went = backup::finish(&c.folder, &copies_dir);
        let (store, notice) = backup::open_or_restore(&c.folder.join("prometheus.db"), &copies_dir)?;
        let notice = notice.or(went);
        let store = Arc::new(store);
        skills::give(&store)?;
        let skills = skills::Skills::new(c.addresses.github.web.clone());
        let web = Arc::new(web::Web::new(store.clone(), c.addresses.web.clone()));
        let github = Arc::new(github::GitHub::new(store.clone(), c.secrets.clone(), c.addresses.github.clone(), c.folder.clone(), c.tell.clone()));
        let hub = Arc::new(Hub::new(store.clone(), c.secrets, c.addresses));
        let agent = Arc::new(agent::Agent::new(store.clone(), c.folder.clone(), c.builds, c.runner, c.screen, c.tell.clone()));
        agent.pick_up();
        let answers = chat::Answers::new(store.clone(), hub.clone(), c.tell.clone(), tools::Toolbox { always: c.tools, web: web.clone(), store: store.clone(), agent: agent.clone(), github: github.clone(), updates: c.updates });
        let checked = Arc::new(backup::Checked::default());
        let external = Arc::new(backup::External::new(&c.folder));
        keep_copies(store.clone(), copies_dir.clone(), c.tell, checked.clone(), external.clone());
        Ok(App { store, hub, web, answers, agent, github, copies_dir, checked, external, notice, deleted_facts: Mutex::default(), skills })
    }

    pub fn copies_dir(&self) -> &Path {
        &self.copies_dir
    }

    /// Something is being written that doesn't wait for the person.
    pub fn works(&self) -> bool {
        let asking: Vec<String> = self.answers.open_questions().into_iter().map(|o| o.chat).collect();
        self.answers.busy_chats().iter().any(|c| !asking.contains(c))
    }

    /// Stops every answer and saves its text, and closes what was opened with Play. Called when the app closes.
    pub async fn close(&self) {
        self.agent.apps.close_all(None).await;
        self.answers.stop_all().await;
    }
}

fn keep_copies(store: Arc<Store>, dir: PathBuf, tell: Tell, checked: Arc<backup::Checked>, external: Arc<backup::External>) {
    tokio::spawn(async move {
        loop {
            let (store, dir, checked) = (store.clone(), dir.clone(), checked.clone());
            let made = tokio::task::spawn_blocking(move || {
                let day = backup::today();
                checked.run(&store, &dir, &day)?;
                Ok::<_, Problem>(dir.join(format!("prometheus-{day}.db")))
            }).await;
            if let Ok(Ok(path)) = &made {
                external.queue(path.clone());
            }
            if let Ok(Err(p)) = made {
                (tell)(events::Event::Problem { problem: Problem { code: "copy_failed".into(), ..p } });
            }
            tokio::time::sleep(Duration::from_secs(3600)).await;
        }
    });
}

/// Decode a locally prepared Word or PDF export before the save dialog opens.
pub fn document_bytes(text: &str) -> Result<Vec<u8>> {
    use base64::Engine;
    let invalid = || Problem::new("bad_file");
    if text.len() > 16 * 1024 * 1024 {
        return Err(invalid());
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(text).map_err(|_| invalid())?;
    if !bytes.starts_with(b"%PDF-") && !bytes.starts_with(b"PK\x03\x04") {
        return Err(invalid());
    }
    Ok(bytes)
}
