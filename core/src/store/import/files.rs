use super::{check, invalid, Export, Message};
use super::super::links::answer_of;
use crate::problem::Result;
use crate::skills;
use crate::store::{zipped::Zip, Needs, Origin, ZIP};
use rusqlite::{params, Connection};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use zip::ZipArchive;

#[derive(Deserialize)]
pub(super) struct Item {
    pub id: String, name: String, size: i64, kind: String,
    #[serde(default)]
    made: bool,
    link: Option<Link>,
}

#[derive(Deserialize)]
struct Link { chat: Option<String>, creation: Option<String>, language: String, kind: String, local: bool }

#[derive(Deserialize)]
pub(super) struct Content { path: String, mime: String, zip: Option<Zip>, link: Option<LinkHistory> }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LinkHistory { act: String, created_at: i64 }

// Older ZIPs recorded some edits only on the card shown under the answer.
// Read just that evidence. No tool or undo operation is restored.
#[derive(Deserialize)]
pub(super) struct Step {
    #[serde(default)]
    shown: serde_json::Value,
}

impl Item {
    pub(super) fn retained(&self, data: &Export, messages: &BTreeMap<&str, &Message>) -> bool {
        let Some(answer) = self.link.as_ref().and_then(|l| l.creation.as_deref()).map(answer_of) else { return false };
        data.contents.get(&self.id).and_then(|c| c.link.as_ref()).is_some_and(|l| l.act == "changed")
            && messages.get(answer).is_some_and(|m| m.role == "assistant")
    }

    fn legacy_act(&self, message: &Message) -> &'static str {
        for step in &message.steps {
            let card = &step.shown;
            if card["version"] == self.id && card["did"] == "change" && card["same"] != true {
                return if card["undone"] == true { "undone" } else { "changed" };
            }
        }
        "brought"
    }

    fn insert_link(&self, db: &Connection, history: Option<&LinkHistory>, message: Option<&Message>) -> Result<()> {
        let Some(l) = &self.link else {
            return if history.is_none() { Ok(()) } else { Err(invalid()) };
        };
        let (act, at) = match history {
            Some(h) => (h.act.as_str(), h.created_at),
            None => message.map_or(("brought", 0), |m| (self.legacy_act(m), m.created_at)),
        };
        let answer = l.creation.as_deref().map(answer_of);
        if self.kind != "text" || (answer.is_none() && act != "brought") || at < 0 || at == i64::MAX { return Err(invalid()); }
        // All files are inserted before the archive's messages. A missing original is fine,
        // but the link must never change a Craft already on this computer.
        if let Some(id) = answer {
            check(id)?;
            if db.prepare_cached("SELECT 1 FROM messages WHERE id=?")?.exists([id])? { return Err(invalid()); }
        }
        db.execute("INSERT INTO links(file_id,creation_id,chat_id,answer_id,kind,language,local,act,created_at) VALUES(?,?,?,?,?,?,?,?,?)",
            params![self.id,l.creation,l.chat,answer,l.kind,l.language,l.local,act,at])?;
        Ok(())
    }
}

#[derive(Deserialize)]
pub(super) struct Past { versions: Vec<Version>, kept: BTreeMap<String, String> }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Version { id: String, answer_id: String, created_at: i64, path: String }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Skill {
    id: String, name: String, about: String, when: String, maker: String,
    needs: Needs, created_at: i64, files: Vec<String>,
}

pub(super) struct Archive { zip: ZipArchive<File>, left: usize }

impl Archive {
    pub fn open(path: &Path) -> Result<(Self, Export, String)> {
        let zip = ZipArchive::new(File::open(path)?).map_err(|_| invalid())?;
        if zip.len() > 100_000 { return Err(invalid()); }
        let mut archive = Self { zip, left: 1024 << 20 };
        let raw = archive.read("everything.json", 96 << 20)?;
        let data: Export = serde_json::from_slice(&raw)?;
        if data.format != 1 { return Err(invalid()); }
        Ok((archive, data, format!("{:02x?}", &Sha256::digest(&raw)[..])))
    }

    // Nothing is unpacked on disk. Check actual bytes even for a lying directory.
    fn read(&mut self, name: &str, max: usize) -> Result<Vec<u8>> {
        let file = self.zip.by_name(name).map_err(|_| invalid())?;
        let limit = max.min(self.left);
        if file.is_symlink() || file.encrypted() || file.is_dir() || file.size() > limit as u64 { return Err(invalid()); }
        let mut bytes = vec![];
        file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
        if bytes.len() > limit { return Err(invalid()); }
        self.left -= bytes.len();
        Ok(bytes)
    }

    // Earlier exports have human-readable names but no ID to path map.
    fn legacy(&self, item: &Item, folder: &str, used: &mut HashSet<String>) -> Result<String> {
        let name = match &item.link {
            Some(l) if l.chat.is_some() => format!("{}.md", item.name),
            Some(l) if !item.name.ends_with(&format!(".{}", l.language)) => format!("{}.{}", item.name, l.language),
            _ => item.name.clone(),
        };
        let (stem, end) = name.rsplit_once('.').map_or((name.as_str(), String::new()), |(s,e)| (s,format!(".{e}")));
        for ending in [end.clone(), format!("{end}.txt")] {
            let file = crate::export::file_name(stem, &ending, used);
            let path = format!("{folder}/{file}");
            if self.zip.index_for_name(&path).is_some() { return Ok(path); }
            used.remove(&file.to_lowercase());
        }
        Err(invalid())
    }

    pub fn insert(&mut self, db: &Connection, f: &Item, data: &Export, folder: &str, used: &mut HashSet<String>, message: Option<&Message>) -> Result<()> {
        check(&f.id)?;
        let meta = data.contents.get(&f.id);
        let path = match meta {
            Some(c) if c.path.starts_with("Files/") || c.path.starts_with("Projects/") => c.path.clone(),
            None if data.contents.is_empty() => self.legacy(f,folder,used)?,
            _ => return Err(invalid()),
        };
        let bytes = self.read(&path, 24 << 20)?;
        let (mime, text, image) = match f.kind.as_str() {
            "image" => {
                let mime = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") { "image/png" }
                    else if bytes.starts_with(&[255,216,255]) { "image/jpeg" } else { return Err(invalid()); };
                (mime, None, Some(bytes))
            }
            "text" => {
                let mime = meta.map_or("text/plain", |c| c.mime.as_str());
                let text = if mime == ZIP {
                    let zip = meta.and_then(|c| c.zip.clone()).ok_or_else(invalid)?.checked(true)?;
                    serde_json::to_string(&zip)?
                } else { String::from_utf8(bytes).map_err(|_| invalid())? };
                (mime,Some(text),None)
            }
            _ => return Err(invalid()),
        };
        db.execute("INSERT INTO files(id,name,kind,mime,size,text,data) VALUES(?,?,?,?,?,?,?)", params![f.id,f.name,f.kind,mime,f.size,text,image])?;
        f.insert_link(db, meta.and_then(|c| c.link.as_ref()), message)?;
        if f.made { db.execute("INSERT INTO made_files(file_id,local) VALUES(?,1)", [&f.id])?; }
        if let Some(history) = data.file_history.get(&f.id) {
            for v in &history.versions {
                if !v.path.starts_with("FileHistory/") { return Err(invalid()); }
                let text = String::from_utf8(self.read(&v.path, 20 << 20)?).map_err(|_| invalid())?;
                db.execute("INSERT INTO file_versions VALUES(?,?,?,?,?)", params![v.id,f.id,v.answer_id,v.created_at,text])?;
            }
            for (name,value) in &history.kept {
                db.execute("INSERT INTO file_kept VALUES(?,?,?)", params![f.id,name,value])?;
            }
        }
        Ok(())
    }

    pub fn skill(&mut self, db: &Connection, s: Skill) -> Result<()> {
        check(&s.id)?;
        if s.name.is_empty() || skills::command_for(&s.name) != s.name || s.files.len() > 400 { return Err(invalid()); }
        let folder = format!("Skills/{}", s.name);
        let file = String::from_utf8(self.read(&format!("{folder}/SKILL.md"), 6 << 20)?).map_err(|_| invalid())?;
        let words = skills::portable_words(&file, &s.name);
        if words.is_empty() { return Err(invalid()); }
        let needs = match s.needs { Needs::Nothing => "", Needs::Folder => "folder", Needs::Programs => "programs" };
        // Require an explicit decision before using imported instructions, especially online.
        let origin = serde_json::to_string(&Origin::File { name: "SKILL.md".into() })?;
        db.execute("INSERT INTO skills(id,name,about,use_when,words,maker,origin,needs,is_on,alone,stays,created_at,changed_at)
            VALUES(?,?,?,?,?,?,?,?,0,0,1,?,?)", params![s.id,s.name,s.about,s.when,words,s.maker,origin,needs,s.created_at,s.created_at])?;
        let mut left = 12 << 20;
        for name in s.files {
            if !skills::portable_file(&name) { return Err(invalid()); }
            let bytes = self.read(&format!("{folder}/{name}"), left.min(6 << 20))?;
            left -= bytes.len();
            db.execute("INSERT INTO skill_files VALUES(?,?,?)", params![s.id,name,bytes])?;
        }
        Ok(())
    }
}
