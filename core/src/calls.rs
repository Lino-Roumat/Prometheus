//! Everything the screen can ask for, by name. The app and the test bridge both come through here.

use crate::agent::undo::Edited;
use crate::models::{Model, PRESETS};
use crate::preview::Previews;
use crate::problem::{Problem, Result};
use crate::store::{ChatChange, Fact, NewFile, ProjectChange, Service, PRIVATE};
use crate::tools::Reply;
use crate::{backup, export, App};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;

#[derive(Deserialize)]
struct Connect {
    /// Given when changing the key of a service that is already there.
    id: Option<String>,
    kind: String,
    name: String,
    url: String,
    key: String,
}

#[derive(Deserialize)]
struct Change {
    id: String,
    #[serde(flatten)]
    change: ChatChange,
}

#[derive(Deserialize)]
struct ChangeProject {
    /// None makes a new project.
    id: Option<String>,
    #[serde(flatten)]
    change: ProjectChange,
}

/// Undoes what an answer changed in the project's folder, or brings it back.
#[derive(Deserialize)]
struct UndoChanges {
    id: String,
    #[serde(default)]
    back: bool,
    edited: Edited,
}

#[derive(Deserialize)]
struct SeeChange {
    id: String,
    path: String,
}

#[derive(Deserialize)]
struct ProjectFile {
    id: String,
    file: String,
}

#[derive(Deserialize)]
struct FileWords {
    id: String,
    /// An older one, counted from 0. None for what it says now.
    version: Option<i64>,
}

#[derive(Deserialize)]
struct ZipPiece {
    id: String,
    at: u64,
    piece: String,
    last: bool,
}

#[derive(Deserialize)]
struct WriteFact {
    /// None adds a new one.
    id: Option<String>,
    #[serde(flatten)]
    fact: Fact,
}

#[derive(Deserialize)]
struct DeleteFacts {
    /// None deletes everything.
    id: Option<String>,
}

#[derive(Deserialize)]
struct Choose {
    id: String,
    model: Model,
    on: bool,
}

#[derive(Deserialize)]
pub(crate) struct Id {
    pub id: String,
}

/// The answer to a step that asks.
#[derive(Deserialize)]
struct Replied {
    id: String,
    #[serde(flatten)]
    reply: Reply,
}

#[derive(Deserialize)]
struct Search {
    text: String,
    scope: Option<crate::store::SearchScope>,
}

#[derive(Deserialize)]
struct Key {
    id: String,
    key: String,
}

#[derive(Deserialize)]
struct Switch {
    id: String,
    on: bool,
}

#[derive(Deserialize)]
struct Setting {
    key: String,
    value: Value,
}

pub(crate) fn given<T: DeserializeOwned>(v: Value) -> Result<T> {
    Ok(serde_json::from_value(v)?)
}

pub(crate) fn answer(v: impl Serialize) -> Result<Value> {
    Ok(serde_json::to_value(v)?)
}

impl App {
    pub async fn call(&self, name: &str, args: Value) -> Result<Value> {
        let (store, hub) = (&self.store, &self.hub);
        match name {
            "start" => answer(json!({
                "chats": store.chats()?, "projects": store.projects()?, "busy": self.answers.busy_chats(), "waiting": self.answers.waiting_chats(), "asking": self.answers.open_questions(), "settings": store.settings()?,
                "favourites": store.favourites()?, "presets": PRESETS, "notice": self.notice, "version": env!("CARGO_PKG_VERSION"), "apps": self.agent.apps.all_now(), "update": self.updates().now(), "skills": store.skills()?,
            })),
            "chats" => answer(store.chats()?),
            "chat" => self.show(&given::<Id>(args)?.id),
            "search" => {
                let s: Search = given(args)?;
                match s.scope {
                    Some(scope) => answer(store.workspace(&s.text, scope)?),
                    None => answer(store.search(&s.text)?),
                }
            }
            "change_chat" => {
                let c: Change = given(args)?;
                answer(store.change_chat(&c.id, &c.change)?)
            }
            "delete_chat" => {
                self.answers.delete_chat(&given::<Id>(args)?.id).await?;
                Ok(Value::Null)
            }
            "projects" => answer(store.projects()?),
            "save_project" => {
                let c: ChangeProject = given(args)?;
                answer(match &c.id {
                    Some(id) => store.change_project(id, &c.change)?,
                    None => store.new_project(&c.change)?,
                })
            }
            "delete_project" => {
                self.answers.delete_project(&given::<Id>(args)?.id).await?;
                Ok(Value::Null)
            }
            "forget_folder" => self.move_to(&given::<Id>(args)?.id, None),
            "undo_changes" => {
                let u: UndoChanges = given(args)?;
                self.answers.check_free(&store.message(&u.id)?.chat_id)?;
                answer(self.agent.undo(&u.id, u.back, u.edited).await?)
            }
            "apps" => answer(self.agent.apps.of(&given::<Id>(args)?.id)?),
            "phone_app" => answer(self.agent.phone_app(&given::<Id>(args)?.id)?),
            "close_app" => {
                self.agent.apps.close(&given::<Id>(args)?.id).await;
                Ok(Value::Null)
            }
            "see_change" => {
                let c: SeeChange = given(args)?;
                self.agent.see(&c.id, c.path).await
            }
            "add_project_file" => {
                let f: ProjectFile = given(args)?;
                answer(store.add_project_file(&f.id, &f.file)?)
            }
            "change_file" => {
                self.change_file(given(args)?)?;
                Ok(Value::Null)
            }
            "add_zip_piece" => {
                let p: ZipPiece = given(args)?;
                self.agent.zips.add(store, &p.id, p.at, &p.piece, p.last)?;
                Ok(Value::Null)
            }
            "remove_project_file" => {
                let f: ProjectFile = given(args)?;
                let left = store.remove_project_file(&f.id, &f.file)?;
                self.agent.zips.tidy(store);
                answer(left)
            }
            "memories" => answer(store.memories()?),
            "write_fact" => {
                let w: WriteFact = given(args)?;
                answer(store.write_fact(w.id.as_deref(), &w.fact)?)
            }
            "delete_facts" => {
                let gone = store.delete_facts(given::<DeleteFacts>(args)?.id.as_deref())?;
                *self.deleted_facts.lock().unwrap_or_else(|e| e.into_inner()) = gone;
                Ok(Value::Null)
            }
            "undo_delete" => answer(store.put_back(&std::mem::take(&mut *self.deleted_facts.lock().unwrap_or_else(|e| e.into_inner())))?),
            "unlearn" => {
                let id = given::<Id>(args)?.id;
                store.unlearn(&id)?;
                answer(store.message(&id)?)
            }
            "ask" => self.ask(given(args)?),
            "ready" => self.ready(given(args)?),
            "allow_changes" => self.allow_changes(&given::<Id>(args)?.id),
            "again" => self.again(given(args)?),
            "branch" => self.show(&store.branch(&given::<Id>(args)?.id)?),
            "stop_threads" => answer(self.answers.stop_jobs(&given::<Id>(args)?.id)?),
            "resume_threads" => answer(self.answers.resume_jobs(&given::<Id>(args)?.id)?),
            "stop" => {
                self.answers.stop(&given::<Id>(args)?.id);
                Ok(Value::Null)
            }
            "reply" => {
                let r: Replied = given(args)?;
                answer(self.answers.reply(&r.id, r.reply)?)
            }
            "answer_card" => self.answer_card(given(args)?),
            "undo_step" => {
                crate::inside::undo(&self.answers, &given::<Id>(args)?.id).await?;
                Ok(Value::Null)
            }
            "change_plan" => self.change_plan(args),
            "bring_back" => self.bring_back(&given::<Id>(args)?.id),
            "delete_message" => self.delete_message(&given::<Id>(args)?.id).await,
            "add_file" => answer(store.add_file(given::<NewFile>(args)?)?),
            "picture" => answer(store.picture(&given::<Id>(args)?.id)?),
            "shot" => answer(store.shot_shown(&given::<Id>(args)?.id)?),
            "file_words" => {
                let f: FileWords = given(args)?;
                match f.version {
                    Some(n) => answer(store.older_words(&f.id, n)?),
                    None => answer(store.file(&f.id)?.text),
                }
            }
            "zip_files" => answer(store.file(&given::<Id>(args)?.id)?.zip),
            "sources" => {
                let mut all = hub.sources().await?;
                self.answers.correct(&mut all);
                answer(all)
            }
            "open_app" => answer(hub.start(&given::<Id>(args)?.id).await?),
            "free_app" => answer(hub.free(&given::<Id>(args)?.id).await?),
            "unlock_app" => {
                let k: Key = given(args)?;
                answer(hub.unlock(&k.id, k.key.trim()).await?)
            }
            "connect" => {
                let c: Connect = given(args)?;
                // one of each known service; any number of others
                let new = if c.kind == "other" { format!("other-{}", crate::store::new_id()) } else { c.kind.clone() };
                let service = match c.id {
                    Some(id) => store.services()?.into_iter().find(|s| s.id == id).ok_or_else(|| Problem::new("service_gone"))?,
                    None => Service { id: new, kind: c.kind, name: c.name.trim().into(), url: c.url },
                };
                let id = service.id.clone();
                let models = hub.connect(service, &c.key).await?;
                answer(json!({ "id": id, "models": models }))
            }
            "offered" => answer(hub.offered(&given::<Id>(args)?.id).await?),
            "choose_model" => {
                let c: Choose = given(args)?;
                answer(store.choose_model(&c.id, &c.model, c.on)?)
            }
            "disconnect" => answer(hub.disconnect(&given::<Id>(args)?.id)?),
            "favourite" => {
                let s: Switch = given(args)?;
                answer(store.set_favourite(&s.id, s.on)?)
            }
            "repo_request" => {
                let key = format!("{PRIVATE}repo_request");
                match args.get("words") {
                    None => answer(store.setting(&key)?),
                    Some(Value::Null) => answer(store.drop_setting(&key)?),
                    Some(v @ Value::String(_)) => answer(store.set_setting(&key, v)?),
                    _ => Err(Problem::new("bad_request")),
                }
            }
            "save_drafts" => answer(store.save_drafts(given(args)?)?),
            "recover_drafts" if args["desktop"] == true => store.desktop_drafts(),
            "recover_drafts" => answer(store.setting("back")?),
            "set" => {
                let s: Setting = given(args)?;
                if s.key.starts_with(PRIVATE) {
                    return Err(Problem::new("bad_request"));
                }
                if s.key == "memory" {
                    store.start_learning_from_now()?;
                }
                answer(store.set_setting(&s.key, &s.value)?)
            }
            "web" => answer(self.web.status()?),
            "copies" => {
                let days: Vec<String> = backup::copies(&self.copies_dir).iter().filter_map(|p| Some(p.file_stem()?.to_str()?.trim_start_matches("prometheus-").chars().take(10).collect())).collect();
                if args["status"] == true {
                    return Ok(json!({ "latest": days.last(), "checked": self.checked.day(&self.copies_dir) }));
                }
                answer(days)
            }
            "check_update" => {
                // the screens hear how it goes
                drop(self.updates().look_now());
                answer(())
            }
            "seen_update" => {
                self.updates().seen();
                Ok(Value::Null)
            }
            "link_creation" | "link_chat" => self.link_call(name, args),
            _ if name.contains("skill") => self.skill_call(name, args).await,
            _ if name.starts_with("creation") || name == "page_tried" => self.creation_call(name, args),
            _ => self.github_call(name, args).await,
        }
    }

    /// Writes everything to one zip. Not part of `call`: only the app itself chooses where files go.
    pub async fn export(&self, to: &Path) -> Result<usize> {
        let (store, to) = (self.store.clone(), to.to_path_buf());
        tokio::task::spawn_blocking(move || export::write(&store, &to)).await.map_err(|e| Problem::new("files").detail(e.to_string()))?
    }

    /// The folder the coding agent works in. Not part of `call`: only the person chooses it, in a window of the app.
    pub fn set_folder(&self, project: &str, folder: &Path) -> Result<Value> {
        let folder = self.agent.check_folder(folder)?;
        self.move_to(project, Some(&folder))
    }

    pub(crate) fn move_to(&self, project: &str, folder: Option<&str>) -> Result<Value> {
        let before = self.folder_of(project)?;
        let now = self.store.set_project_folder(project, folder)?;
        self.agent.left(before)?;
        answer(now)
    }

    pub fn folder_of(&self, project: &str) -> Result<Option<String>> {
        Ok(self.store.project(project)?.folder)
    }

    /// The folder of a project, or the one a chat builds in, for the person to open.
    pub fn folder_to_open(&self, id: &str) -> Result<Option<String>> {
        match self.folder_of(id) {
            Err(p) if p.code == "not_found" => Ok(self.store.works_in(id)?.map(|w| w.folder)),
            folder => folder,
        }
    }

    /// Opens what the agent made. Only the PC can: a phone has no window for it there.
    /// Keeps a page for the sealed preview and returns its place there. `ask` is the question of a model that tries
    /// out a page of a project's folder, which then gets the files beside it.
    pub fn preview(&self, pages: &Previews, page: &str, ask: Option<&str>) -> String {
        match ask.and_then(|a| self.agent.pages.beside(a)) {
            Some(beside) => pages.add_beside(page, &beside),
            None => pages.add(page),
        }
    }

    pub async fn play(&self, step: &str) -> Result<Option<crate::agent::apps::Opened>> {
        self.agent.apps.play(step).await
    }

    /// A file an answer made or changed, for the person to open.
    pub fn file_of(&self, message: &str, path: &str) -> Result<std::path::PathBuf> {
        self.agent.to_open(message, path)
    }
}
