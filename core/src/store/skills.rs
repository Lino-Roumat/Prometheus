//! The skills on this PC, and which question was asked with which.

use super::{new_id, now, Store};
use crate::chat::tokens;
use crate::problem::{Problem, Result};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

/// Where a skill came from.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "is", rename_all = "lowercase")]
pub enum Origin {
    /// From the list in Prometheus.
    Ready,
    /// The person wrote it, or saved it from a chat.
    Own,
    File { name: String },
    /// `version` is the commit it was read at, `branch` where to look for a newer one, or empty for the usual one.
    Github { repo: String, path: String, version: String, branch: String },
}

impl Origin {
    /// The same place, whatever version.
    pub fn place(&self) -> String {
        match self {
            Origin::Ready => "ready".into(),
            Origin::Own => "own".into(),
            Origin::File { name } => format!("file {name}"),
            Origin::Github { repo, path, .. } => format!("github {}/{path}", repo.to_lowercase()),
        }
    }
}

/// What has to be there before a skill can do its work.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Needs {
    #[default]
    Nothing,
    /// A project with a folder.
    Folder,
    /// The same, with programs allowed to run there.
    Programs,
}

impl Needs {
    fn text(self) -> &'static str {
        match self {
            Needs::Nothing => "",
            Needs::Folder => "folder",
            Needs::Programs => "programs",
        }
    }
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub about: String,
    pub when: String,
    #[serde(skip)]
    pub words: String,
    #[serde(skip)]
    pub short: Option<String>,
    pub maker: String,
    pub icon: String,
    pub origin: Origin,
    pub needs: Needs,
    pub on: bool,
    pub alone: bool,
    pub stays: bool,
    pub created_at: i64,
    pub used_at: i64,
    /// About how much of a model's memory it takes: as it is, and the short one.
    pub tokens: u64,
    pub short_tokens: Option<u64>,
    /// The names of what came with it.
    pub files: Vec<String>,
}

/// A skill about to be saved.
#[derive(Clone, Debug)]
pub struct NewSkill {
    pub name: String,
    pub about: String,
    pub when: String,
    pub words: String,
    pub short: Option<String>,
    pub maker: String,
    pub icon: String,
    pub origin: Origin,
    pub needs: Needs,
    pub alone: bool,
    pub stays: bool,
    pub files: Vec<(String, Vec<u8>)>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct SkillChange {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alone: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stays: Option<bool>,
}

/// The skill a question was asked with.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SkillUse {
    pub name: String,
    #[serde(skip)]
    pub words: String,
    /// No service online gets the words.
    #[serde(skip)]
    pub stays: bool,
}

const COLUMNS: &str = "id, name, about, use_when, words, short, maker, icon, origin, needs, is_on, alone, stays, created_at, used_at";

fn read(r: &Row) -> rusqlite::Result<Skill> {
    let (words, short): (String, Option<String>) = (r.get(4)?, r.get(5)?);
    let needs = match r.get::<_, String>(9)?.as_str() {
        "folder" => Needs::Folder,
        "programs" => Needs::Programs,
        _ => Needs::Nothing,
    };
    Ok(Skill {
        id: r.get(0)?,
        name: r.get(1)?,
        about: r.get(2)?,
        when: r.get(3)?,
        tokens: tokens(&words),
        short_tokens: short.as_deref().map(tokens),
        words,
        short,
        maker: r.get(6)?,
        icon: r.get(7)?,
        origin: serde_json::from_str(&r.get::<_, String>(8)?).unwrap_or(Origin::Own),
        needs,
        on: r.get(10)?,
        alone: r.get(11)?,
        stays: r.get(12)?,
        created_at: r.get(13)?,
        used_at: r.get(14)?,
        files: vec![],
    })
}

// Hide only the retired built-in on upgrades and restore. Leave saved rows and personal skills intact.
fn available(s: &Skill) -> bool {
    s.origin != Origin::Ready || s.name != "make-a-game"
}

fn load(db: &Connection, column: &str, value: &str) -> Result<Option<Skill>> {
    let found = db.prepare_cached(&format!("SELECT {COLUMNS} FROM skills WHERE {column} = ?1"))?.query_row([value], read).optional()?;
    found.filter(available).map(|s| with_files(db, s)).transpose()
}

fn with_files(db: &Connection, mut s: Skill) -> Result<Skill> {
    s.files = db.prepare_cached("SELECT name FROM skill_files WHERE skill_id = ?1 ORDER BY name")?.query_map([&s.id], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(s)
}

/// A name that no other skill has.
fn free_name(db: &Connection, wanted: &str, own: Option<&str>) -> Result<String> {
    let taken = |name: &str| db.prepare_cached("SELECT 1 FROM skills WHERE name = ?1 AND id IS NOT ?2")?.exists(params![name, own]);
    for n in 1.. {
        let name = if n == 1 { wanted.to_string() } else { format!("{wanted}-{n}") };
        if !taken(&name)? {
            return Ok(name);
        }
    }
    unreachable!()
}

fn write(db: &Connection, id: &str, name: &str, s: &NewSkill, at: i64) -> Result<()> {
    db.execute(
        "INSERT INTO skills (id, name, about, use_when, words, short, maker, icon, origin, needs, alone, stays, created_at, changed_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13)
         ON CONFLICT (id) DO UPDATE SET name = ?2, about = ?3, use_when = ?4, words = ?5, short = ?6, maker = ?7, icon = ?8, origin = ?9, needs = ?10, stays = ?12, changed_at = ?13",
        params![id, name, s.about, s.when, s.words, s.short, s.maker, s.icon, serde_json::to_string(&s.origin)?, s.needs.text(), s.alone, s.stays, at],
    )?;
    db.execute("DELETE FROM skill_files WHERE skill_id = ?1", [id])?;
    for (file, data) in &s.files {
        db.execute("INSERT OR REPLACE INTO skill_files (skill_id, name, data) VALUES (?1, ?2, ?3)", params![id, file, data])?;
    }
    Ok(())
}

/// Saves with a question what it was asked with.
pub(super) fn mark(db: &Connection, message: &str, used: &SkillUse) -> Result<()> {
    db.execute("INSERT INTO skill_uses (message_id, name, words, stays) VALUES (?1, ?2, ?3, ?4)", params![message, used.name, used.words, used.stays])?;
    db.execute("UPDATE skills SET used_at = ?2 WHERE name = ?1", params![used.name, now()])?;
    Ok(())
}

pub(super) fn of_message(db: &Connection, message: &str) -> Result<Option<SkillUse>> {
    let sql = "SELECT name, words, stays FROM skill_uses WHERE message_id = ?1";
    Ok(db.prepare_cached(sql)?.query_row([message], |r| Ok(SkillUse { name: r.get(0)?, words: r.get(1)?, stays: r.get(2)? })).optional()?)
}

/// For a chat that is branched off.
pub(super) fn copy_use(db: &Connection, from: &str, to: &str) -> Result<()> {
    db.execute("INSERT INTO skill_uses (message_id, name, words, stays) SELECT ?2, name, words, stays FROM skill_uses WHERE message_id = ?1", [from, to])?;
    Ok(())
}

impl Store {
    pub fn skills(&self) -> Result<Vec<Skill>> {
        let db = self.db();
        let all: Vec<Skill> = db.prepare_cached(&format!("SELECT {COLUMNS} FROM skills ORDER BY name"))?.query_map([], read)?.collect::<rusqlite::Result<_>>()?;
        all.into_iter().filter(available).map(|s| with_files(&db, s)).collect()
    }

    pub fn skill(&self, id: &str) -> Result<Skill> {
        load(&self.db(), "id", id)?.ok_or_else(|| Problem::new("not_found"))
    }

    pub fn skill_named(&self, name: &str) -> Result<Option<Skill>> {
        load(&self.db(), "name", name)
    }

    /// Everything that came with a skill.
    pub fn skill_files(&self, id: &str) -> Result<Vec<(String, Vec<u8>)>> {
        Ok(self.db().prepare_cached("SELECT name, data FROM skill_files WHERE skill_id = ?1 ORDER BY name")?.query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?)
    }

    pub fn skill_file(&self, id: &str, name: &str) -> Result<Vec<u8>> {
        Ok(self.db().query_row("SELECT data FROM skill_files WHERE skill_id = ?1 AND name = ?2", [id, name], |r| r.get(0))?)
    }

    /// Saves new skills, all or none. One whose name is taken gets a number. Returns their names.
    pub fn add_skills(&self, all: &[NewSkill]) -> Result<Vec<Skill>> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let mut out = vec![];
        // one after the other, so that lists keep their order
        for (s, at) in all.iter().zip(now()..) {
            let id = new_id();
            write(&tx, &id, &free_name(&tx, &s.name, None)?, s, at)?;
            out.extend(load(&tx, "id", &id)?);
        }
        tx.commit()?;
        Ok(out)
    }

    /// Other words for one that is there. Whether it is on, and may start by itself, stays as the person set it.
    pub fn rewrite_skill(&self, id: &str, s: &NewSkill) -> Result<Skill> {
        let mut db = self.db();
        let tx = db.transaction()?;
        load(&tx, "id", id)?.ok_or_else(|| Problem::new("not_found"))?;
        write(&tx, id, &free_name(&tx, &s.name, Some(id))?, s, now())?;
        let now = load(&tx, "id", id)?.ok_or_else(|| Problem::new("not_found"))?;
        tx.commit()?;
        Ok(now)
    }

    pub fn change_skill(&self, id: &str, c: &SkillChange) -> Result<Skill> {
        let sql = "UPDATE skills SET is_on = coalesce(?2, is_on), alone = coalesce(?3, alone), stays = coalesce(?4, stays) WHERE id = ?1";
        self.db().execute(sql, params![id, c.on, c.alone, c.stays])?;
        self.skill(id)
    }

    pub fn delete_skill(&self, id: &str) -> Result<()> {
        self.db().execute("DELETE FROM skills WHERE id = ?1", [id])?;
        Ok(())
    }

    /// A model started it, so it is one of those that are used.
    pub fn skill_was_used(&self, id: &str) -> Result<()> {
        self.db().execute("UPDATE skills SET used_at = ?2 WHERE id = ?1", params![id, now()])?;
        Ok(())
    }

    /// The person wants this answer, and those after it, without these skills.
    pub fn leave_out(&self, answer: &str, names: &[String]) -> Result<()> {
        self.db().execute("UPDATE messages SET without = ?2 WHERE id = ?1", params![answer, serde_json::to_string(names)?])?;
        Ok(())
    }
}
