//! Read only the portable data. An archive cannot grant access to a folder, install
//! credentials, re-enable tools, replay pending jobs, or replace existing rows.
mod files;
mod branches;
use super::{search, Memory, Store, Usage, PRIVATE};
use crate::problem::{Problem, Result};
use rusqlite::{params, Connection};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

fn invalid() -> Problem { Problem::new("import_failed") }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Export {
    format: u32,
    projects: Vec<Project>,
    chats: Vec<History>,
    memory: Vec<Memory>,
    skills: Vec<files::Skill>,
    #[serde(default)]
    contents: BTreeMap<String, files::Content>,
    #[serde(default)]
    retained_changes: Vec<files::Item>,
    copies: Option<BTreeMap<String, String>>,
    #[serde(default)]
    file_history: BTreeMap<String, files::Past>,
    #[serde(default)]
    creations: Vec<Mark>,
}

#[derive(Deserialize)]
struct Mark {
    id: String, pinned: bool, hidden: bool,
    #[serde(default)]
    deleted: bool,
    kept: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Project {
    id: String, name: String, about: String, instructions: String, icon: String, colour: String,
    pinned: bool, archived: bool, created_at: i64, updated_at: i64, files: Vec<files::Item>,
}

#[derive(Deserialize)]
struct History { chat: Chat, head: Option<String>, messages: Vec<Message> }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Chat {
    id: String, title: String, named: bool, pinned: bool, effort: String, project_id: Option<String>,
    archived: bool, created_at: i64, updated_at: i64, branch_of: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Message {
    id: String, chat_id: String, parent_id: Option<String>, role: String, body: String, thinking: String,
    state: String, created_at: i64, model: Option<String>, model_name: Option<String>, place: Option<String>,
    problem: Option<Problem>, usage: Option<Usage>, files: Vec<files::Item>, written_by: Option<String>,
    thinking_ms: Option<i64>, total_ms: Option<i64>, thought_times: Option<Vec<(usize, i64)>>,
    #[serde(default)]
    copied: bool,
    #[serde(default)]
    steps: Vec<files::Step>,
}

fn check(id: &str) -> Result<()> {
    uuid::Uuid::parse_str(id).map(|_| ()).map_err(|_| invalid())
}

impl History {
    fn insert(&self, db: &Connection, projects: &HashSet<&str>) -> Result<()> {
        let c = &self.chat;
        check(&c.id)?;
        if c.project_id.as_deref().is_some_and(|p| !projects.contains(p)) { return Err(invalid()); }
        let head = self.head.as_ref().or_else(|| self.messages.last().map(|m| &m.id));
        db.execute("INSERT INTO chats(id,title,named,pinned,effort,head,project_id,archived,created_at,updated_at)
            VALUES (?,?,?,?,?,?,?,?,?,?)", params![c.id,c.title,c.named,c.pinned,c.effort,head,c.project_id,c.archived,c.created_at,c.updated_at])?;
        search::insert_title(db, &c.id, &c.title)?;
        let mut seen = HashSet::new();
        for m in &self.messages {
            check(&m.id)?;
            if m.chat_id != c.id || m.parent_id.as_ref().is_some_and(|id| !seen.contains(id)) { return Err(invalid()); }
            seen.insert(&m.id);
            let state = match m.state.as_str() { "running" | "waiting" => "interrupted", s => s };
            db.execute("INSERT INTO messages(id,chat_id,parent_id,role,body,thinking,state,created_at,model,model_name,place,
                problem,usage,written_by,thinking_ms,total_ms,thought_times,learned) VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,1)",
                params![m.id,c.id,m.parent_id,m.role,m.body,m.thinking,state,m.created_at,m.model,m.model_name,m.place,
                m.problem.as_ref().map(serde_json::to_string).transpose()?, m.usage.as_ref().map(serde_json::to_string).transpose()?,
                m.written_by,m.thinking_ms,m.total_ms,m.thought_times.as_ref().map(serde_json::to_string).transpose()?])?;
            search::insert_message(db, &m.id)?;
            for (position, file) in m.files.iter().enumerate() {
                db.execute("INSERT INTO message_files VALUES (?,?,?)", params![m.id,file.id,position as i64])?;
            }
        }
        if head.is_some_and(|h| !seen.contains(h)) { return Err(invalid()); }
        Ok(())
    }
}

impl Export {
    fn install(self, store: &Store, mut archive: files::Archive, key: &str) -> Result<bool> {
        let mut db = store.db();
        let tx = db.transaction()?;
        if tx.prepare("SELECT 1 FROM settings WHERE key = ?")?.exists([key])? { return Ok(false); }
        let mut projects = HashSet::new();
        let mut folders = HashSet::new();
        let mut attached = HashSet::new();
        let mut used = HashSet::new();
        for message in self.chats.iter().flat_map(|h| &h.messages) {
            for item in &message.files {
                if attached.insert(&item.id) {
                    archive.insert(&tx, item, &self, "Files", &mut used, Some(message))?;
                }
            }
        }
        for p in &self.projects {
            check(&p.id)?;
            projects.insert(p.id.as_str());
            tx.execute("INSERT INTO projects(id,name,about,instructions,icon,colour,pinned,archived,created_at,updated_at)
                VALUES (?,?,?,?,?,?,?,?,?,?)", params![p.id,p.name,p.about,p.instructions,p.icon,p.colour,p.pinned,p.archived,p.created_at,p.updated_at])?;
            let folder = format!("Projects/{}/Files", crate::export::file_name(&p.name, "", &mut folders));
            let mut used = HashSet::new();
            for item in &p.files {
                if attached.insert(&item.id) { archive.insert(&tx, item, &self, &folder, &mut used, None)?; }
                tx.execute("INSERT INTO project_files VALUES(?,?,?)", params![p.id,item.id,p.created_at])?;
            }
        }
        let messages: BTreeMap<_, _> = self.chats.iter().flat_map(|h| &h.messages).map(|m| (m.id.as_str(), m)).collect();
        for item in &self.retained_changes {
            if !attached.insert(&item.id) || !item.retained(&self, &messages) { return Err(invalid()); }
            archive.insert(&tx, item, &self, "Files", &mut used, None)?;
        }
        let mut chats = HashSet::new();
        for h in &self.chats {
            h.insert(&tx, &projects)?;
            chats.insert(&h.chat.id);
        }
        branches::restore(&tx, &self, &messages)?;
        for m in self.memory {
            check(&m.id)?;
            if m.project_id.as_deref().is_some_and(|p| !projects.contains(p)) || m.chat_id.as_ref().is_some_and(|c| !chats.contains(c)) {
                return Err(invalid());
            }
            tx.execute("INSERT INTO memories(id,kind,project_id,text,chat_id,by_person,learned_at) VALUES (?,?,?,?,?,?,?)",
                params![m.id,m.kind,m.project_id,m.text,m.chat_id,m.by_person,m.learned_at])?;
        }
        for skill in self.skills { archive.skill(&tx, skill)?; }
        for mark in self.creations {
            if let Some(file) = mark.id.strip_prefix("file/") {
                if attached.iter().any(|id| **id == file) {
                    tx.execute("UPDATE made_files SET pinned=?,hidden=?,deleted=? WHERE file_id=?", params![mark.pinned,mark.hidden,mark.deleted,file])?;
                }
                continue;
            }
            let Some(message) = messages.get(super::links::answer_of(&mark.id)) else { continue };
            tx.execute("INSERT INTO creations(id,chat_id,pinned,hidden,deleted) VALUES(?,?,?,?,?)",
                params![mark.id,message.chat_id,mark.pinned,mark.hidden,mark.deleted])?;
            for (name,value) in mark.kept { tx.execute("INSERT INTO kept VALUES(?,?,?)", params![mark.id,name,value])?; }
        }
        tx.execute("INSERT INTO settings VALUES(?, 'true')", [key])?;
        tx.commit()?;
        Ok(true)
    }
}

impl crate::App {
    /// Desktop picker only. The same verified, non-rotating copy as in Settings.
    pub async fn import_export(&self, path: &Path) -> Result<bool> {
        let path = path.to_owned();
        let (archive, data, hash) = tokio::task::spawn_blocking(move || files::Archive::open(&path))
            .await.map_err(|_| invalid())?.map_err(|_| invalid())?;
        let key = format!("{PRIVATE}import:{hash}");
        if self.store.setting(&key)?.is_some() { return Ok(false); }
        self.check_copy(None).await?;
        let store = self.store.clone();
        tokio::task::spawn_blocking(move || data.install(&store, archive, &key)).await.map_err(|_| invalid())?.map_err(|_| invalid())
    }
}
