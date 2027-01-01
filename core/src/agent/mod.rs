//! The coding agent: what a model can do in the folder of a project. The rules were agreed with the person
//! this app is made for; ARCHITECTURE.md lists them.

pub mod apps;
mod best;
mod build;
mod change;
pub mod pieces;
pub(crate) mod look;
mod mobile_play;
mod open;
pub mod page;
mod pages;
mod place;
mod programs;
mod run;
pub mod runner;
mod secrets;
mod seen;
mod session;
mod show;
pub(crate) mod text;
mod to_do;
mod unpack;
pub mod undo;
mod zips;

pub use best::Files;
pub use look::{number, spec, word, ROUNDS};
pub(crate) use pages::TRY;
pub use place::is_secret;
pub use session::Session;
pub(crate) use text::full_difference;
pub(crate) use to_do::{ToDo, TO_DO, Part as Task};

use crate::events::{Event, Tell};
use crate::eyes::Pages;
use crate::problem::{Problem, Result};
use crate::store::{Chat, Store, Works};
use crate::tools::Tools;
use apps::Apps;
use place::Folder;
use runner::Runner;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use undo::{Edited, Outcome, Undo};

pub struct Agent {
    store: Arc<Store>,
    undo: Arc<Undo>,
    runner: Option<Arc<dyn Runner>>,
    screen: pieces::ScreenFile,
    /// What the person opened with Play.
    pub apps: Arc<Apps>,
    /// The pages that are being tried out.
    pub pages: Arc<Pages>,
    failed: Arc<Mutex<BTreeSet<PathBuf>>>,
    pub zips: zips::Zips,
    /// Prometheus's own data, and what belongs to Windows.
    never: Vec<PathBuf>,
    /// Where the folders are that it makes by itself.
    builds: PathBuf,
    tell: Tell,
}

impl Agent {
    pub fn new(store: Arc<Store>, data: PathBuf, builds: PathBuf, runner: Option<Arc<dyn Runner>>, screen: pieces::ScreenFile, tell: Tell) -> Agent {
        let mut never = vec![data.clone()];
        for name in ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "ProgramData"] {
            never.extend(std::env::var_os(name).map(PathBuf::from));
        }
        let never = never.into_iter().filter_map(|p| p.canonicalize().ok()).collect();
        let apps = Arc::new(Apps::new(store.clone(), runner.clone(), tell.clone()));
        Agent { store, undo: Arc::new(Undo::new(data.join("undo"))), runner, screen, apps, pages: Arc::default(), failed: Arc::default(), zips: zips::Zips { dir: data.join("zips"), copies: data.join("copies") }, never, builds, tell }
    }

    /// The work of one answer in the folder of a project, or in the one that was made for its chat.
    pub fn session(&self, works: Works, local: bool) -> Result<Arc<Session>> {
        let root = PathBuf::from(&works.folder).canonicalize().map_err(|_| Problem::new("folder_missing").detail(&works.folder))?;
        Ok(Arc::new(Session {
            build: works.chat.map(|owner| build::Own { owner, local }),
            folder: Folder { root, never: self.never.clone() },
            store: self.store.clone(),
            undo: self.undo.clone(),
            runner: self.runner.clone().filter(|r| r.ready()),
            screen: self.screen.clone(),
            programs: Default::default(),
            pages: self.pages.clone(),
            failed: self.failed.clone(),
            tell: self.tell.clone(),
            state: Default::default(),
        }))
    }

    /// Programs may run here.
    pub fn runs(&self) -> bool {
        self.runner.as_ref().is_some_and(|r| r.ready())
    }

    pub fn tools(&self, session: &Arc<Session>, chat: &Chat) -> Tools {
        let mut tools: Tools = vec![
            Arc::new(look::ListFiles(session.clone())),
            Arc::new(look::ReadFile(session.clone())),
            Arc::new(look::FindText(session.clone())),
            Arc::new(change::EditFile(session.clone())),
            Arc::new(change::WriteFile(session.clone())),
            Arc::new(change::Delete(session.clone())),
            Arc::new(pages::TryPage(session.clone())),
        ];
        // Builds add their own request-scoped ToDo only after counting new outcomes.
        if session.build.is_none() {
            tools.push(Arc::new(ToDo::new(self.store.clone(), true)));
        }
        // a page that was built for the chat is beside it already
        if session.build.is_none() || session.runner.is_some() {
            tools.push(Arc::new(show::ShowApp(session.clone())));
        }
        let zips = self.zips.of(&self.store, &chat.id, chat.project_id.as_deref().unwrap_or("")).unwrap_or_default();
        if !zips.is_empty() {
            tools.push(Arc::new(unpack::Unpack { session: session.clone(), zips }));
        }
        if session.runner.is_some() {
            let run = Arc::new(run::Run { session: session.clone(), secrets: Default::default() });
            tools.push(run.clone());
            tools.push(Arc::new(run::CheckProgram(run.clone())));
            tools.push(Arc::new(run::StopProgram(run)));
        }
        tools
    }

    /// Checks a folder the person chose, and returns how it is written.
    pub fn check_folder(&self, folder: &Path) -> Result<String> {
        self.undo.check(folder).map(|p| place::plain(&p))
    }

    /// A project was deleted. What was kept outside of the saved data for it goes as well, but never its folder.
    pub async fn deleted(&self, project: &str, folder: Option<String>) -> Result<()> {
        self.apps.close_of(project).await;
        self.zips.tidy(&self.store);
        let (store, undo, tell, copies) = (self.store.clone(), self.undo.clone(), self.tell.clone(), self.zips.copies.clone());
        // copies of a big folder take a while, and nothing waits for it
        tokio::task::spawn_blocking(move || {
            // unsure what the person can go back to: keep everything
            let Ok(left) = crate::backup::left(&copies) else { return };
            let used = || left.iter().chain([store.as_ref()]).map(Store::copies_in_use).collect::<Result<Vec<_>>>().map(|all| all.concat());
            if let Err(problem) = undo.tidy(used) {
                tell(Event::Problem { problem });
            }
        });
        self.left(folder)
    }

    /// Two projects can share a folder, and the threads of a chat its own, so it is only left when none has it.
    pub fn left(&self, folder: Option<String>) -> Result<()> {
        if let Some(f) = folder {
            if !self.store.uses_folder(&f)? {
                self.leave(&f);
            }
        }
        Ok(())
    }

    /// The project got another folder, or none.
    fn leave(&self, folder: &str) {
        let Some(runner) = self.runner.clone() else { return };
        let (folder, tell, apps) = (PathBuf::from(folder), self.tell.clone(), self.apps.clone());
        // a big folder takes a while, and nothing waits for it
        tokio::spawn(async move {
            apps.close_all(folder.canonicalize().ok().as_deref()).await;
            let _ = tokio::task::spawn_blocking(move || {
                if let Err(problem) = runner.forget(&folder) {
                    tell(Event::Problem { problem });
                }
            }).await;
        });
    }

    /// Undoes what an answer changed, or brings it back. Answers with what it asks, or how it went.
    pub async fn undo(&self, message: &str, back: bool, edited: Edited) -> Result<Outcome> {
        let copy = self.store.copy_of(message)?;
        let id = copy.message_id.clone();
        let (undo, store) = (self.undo.clone(), self.store.clone());
        let work = tokio::task::spawn_blocking(move || {
            let done = if back { undo.bring_back(&copy.task, edited) } else { undo.undo(&copy.task, edited) }?;
            if matches!(done, Outcome::Done(_)) {
                store.save_changes(&copy.message_id, Some(&json!(undo.summary(&copy.task)?)))?;
            }
            Ok(done)
        });
        let done = work.await.unwrap_or_else(|e| Err(Problem::new("files").detail(e.to_string())))?;
        if matches!(done, Outcome::Done(_)) {
            self.follow(&id, back)?;
        }
        Ok(done)
    }

    /// What an answer changed in one file. Without a `diff` when the file holds no words, or too many.
    pub async fn see(&self, message: &str, path: String) -> Result<Value> {
        let copy = self.store.copy_of(message)?;
        let undo = self.undo.clone();
        let work = tokio::task::spawn_blocking(move || {
            if place::is_secret(&path) {
                return Ok(json!({ "secret": true }));
            }
            Ok(match undo.see(&copy.task, &path)? {
                Some((old, new)) => {
                    let (diff, added, removed) = text::difference(&old, &new);
                    json!({ "diff": diff, "added": added, "removed": removed })
                }
                None => json!({}),
            })
        });
        work.await.unwrap_or_else(|e| Err(Problem::new("files").detail(e.to_string())))
    }

    pub fn to_open(&self, message: &str, path: &str) -> Result<PathBuf> {
        open::place(&self.store, message, path).map(|p| PathBuf::from(place::plain(&p)))
    }

    /// After a crash or a power cut: works out what answers changed that never came to their end.
    pub fn pick_up(&self) {
        self.zips.tidy(&self.store);
        let (store, undo, tell) = (self.store.clone(), self.undo.clone(), self.tell.clone());
        tokio::task::spawn_blocking(move || {
            let done = store.unfinished_changes().and_then(|all| all.into_iter().try_for_each(|c| {
                session::finish(&undo, &store, &c.message_id, &c.task)
            }));
            if let Err(problem) = done {
                tell(Event::Problem { problem });
            }
        });
    }
}
