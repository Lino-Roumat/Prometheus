//! Skills: words that teach a model how to do one kind of task, in the open format many AI apps share. The person
//! starts one with its command, or a model starts one that fits.
//! - `read.rs` reads the format, `bundle.rs` a zip or a repository of them, `fetch.rs` gets them from a link.
//! - `check.rs` says what one needs and warns, before anything is saved.
//! - `tongue.rs` puts the words for the tools there are here. `command.rs` and `tool.rs` start one, `taught.rs` tells
//!   the model about it.
//! - `ready.rs` holds those that come with Prometheus, `programs.rs` lets one run its own programs.
//! - `games.rs` starts the one for games when somebody asks for a game, and says whether its kit fits.
//! - `pictures.rs` and `sounds.rs` tell of the ready pictures and sounds for games, mostly in chats where the skill for
//!   games was not used.
//! - `make.rs` is for the person's own, and those a model writes for them.
//!
//! A skill gives a model words and never a right: whatever it does goes through the same tools and the same
//! questions as without it.

mod bundle;
mod check;
mod command;
mod fetch;
mod games;
mod make;
pub(crate) mod pictures;
pub(crate) mod programs;
mod read;
mod ready;
pub(crate) mod sounds;
mod taught;
mod tongue;
mod tool;

pub(crate) use command::rest;
pub(crate) fn portable_file(path: &str) -> bool {
    !path.contains('\\') && bundle::safe(path)
}
pub(crate) fn portable_words(file: &str, name: &str) -> String {
    read::read(file, name).words
}
pub(crate) use games::{is_tiny, wanted as wants_a_game, NAME as GAME};
pub(crate) use make::{card, Card};
pub(crate) use read::command as command_for;
pub(crate) use ready::give;
pub(crate) use taught::{knows_the_kit, makes_a_game, Taught};
pub(crate) use tongue::USE;
pub(crate) use tool::offered;

use crate::calls::{answer, given, Id};
use crate::problem::{Problem, Result};
use crate::store::{new_id, Needs, NewSkill, Origin, Skill, SkillChange};
use crate::App;
use base64::{engine::general_purpose::STANDARD, Engine};
use bundle::Opened;
use check::{check, is_program, Check};
use ready::Ready;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

/// How many lookups are kept, so that what the person read is what they get.
const LOOKS: usize = 4;
/// The list in Prometheus, as a lookup.
const READY: &str = "ready";
/// The longest text of a file that is shown.
const SHOWN: usize = 200_000;

/// Skills that were looked at, and not saved yet.
struct Look {
    id: String,
    all: Vec<(Opened, Origin)>,
}

pub struct Skills {
    /// Where GitHub answers.
    web: String,
    looks: Mutex<Vec<Arc<Look>>>,
}

/// Whether a skill can work in a chat.
pub(crate) fn fits(needs: Needs, folder: bool, programs: bool) -> bool {
    match needs {
        Needs::Nothing => true,
        Needs::Folder => folder,
        Needs::Programs => folder && programs,
    }
}

/// A skill as it is saved when its maker is all we know of.
fn made(o: &Opened, origin: Origin) -> NewSkill {
    let owner = match &origin {
        Origin::Github { repo, .. } => repo.split('/').next().unwrap_or("").to_string(),
        _ => String::new(),
    };
    NewSkill {
        name: o.read.name.clone(),
        about: o.read.about.clone(),
        when: o.read.when.clone(),
        words: o.read.words.clone(),
        short: None,
        maker: o.read.maker.clone().unwrap_or(owner),
        icon: String::new(),
        needs: check::needs(&o.read, &o.files).0,
        alone: !o.read.only_by_command,
        stays: false,
        files: o.files.clone(),
        origin,
    }
}

/// The files, with their words where there are any.
fn texts(files: &[(String, Vec<u8>)]) -> Vec<Value> {
    files.iter().map(|(name, data)| {
        let text = std::str::from_utf8(data).ok().map(|t| t.chars().take(SHOWN).collect::<String>());
        json!({ "name": name, "size": data.len(), "program": is_program(name), "text": text })
    }).collect()
}

/// Others in the same place that this one sends the model to.
fn leads_to(o: &Opened, all: &[(Opened, Origin)]) -> Vec<String> {
    let says = |n: &str| [format!("`{n}`"), format!("`/{n}`"), format!(":{n}"), format!("\"{n}\""), format!("**{n}**"), format!("{n} skill"), format!("(/{n}")].iter().any(|w| o.read.words.contains(w.as_str()));
    all.iter().map(|(s, _)| &s.read.name).filter(|n| **n != o.read.name && n.contains(|c: char| c == '-' || c.is_alphanumeric()) && n.len() > 3 && says(n)).cloned().collect()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LookFor {
    /// What the person pasted.
    link: Option<String>,
    /// Or a file they opened: its name, and what is in it.
    name: Option<String>,
    data: Option<String>,
}

#[derive(Deserialize)]
struct Found {
    look: String,
    n: usize,
}

#[derive(Deserialize)]
struct Get {
    look: String,
    all: Vec<usize>,
    /// The one that gets these words instead of its own.
    instead: Option<String>,
}

#[derive(Deserialize)]
struct FileOf {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct Change {
    id: String,
    #[serde(flatten)]
    change: SkillChange,
}

impl Skills {
    pub fn new(web: String) -> Skills {
        Skills { web, looks: Mutex::default() }
    }

    fn keep(&self, all: Vec<(Opened, Origin)>) -> Arc<Look> {
        let look = Arc::new(Look { id: new_id(), all });
        let mut looks = self.looks.lock().unwrap_or_else(|e| e.into_inner());
        looks.push(look.clone());
        let old = looks.len().saturating_sub(LOOKS);
        looks.drain(..old);
        look
    }

    fn look(&self, id: &str) -> Result<Arc<Look>> {
        self.looks.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|l| l.id == id).cloned().ok_or_else(|| Problem::new("skill_look_again"))
    }
}

/// One line of a list of skills to get.
fn line(o: &Opened, c: &Check, maker: &str, mine: &[Skill], origin: &Origin) -> Value {
    // the same one, or another with its name
    let same = mine.iter().find(|s| s.name == o.read.name && s.origin.place() == origin.place());
    json!({
        "name": o.read.name, "about": o.read.about, "when": o.read.when, "maker": maker, "needs": c.needs, "notes": c.notes, "alarms": c.alarms, "alone": !o.read.only_by_command,
        "files": o.files.len(), "tokens": crate::chat::tokens(&o.read.words), "have": same.map(|s| &s.id), "taken": mine.iter().any(|s| s.name == o.read.name),
    })
}

/// A skill as a file that other AI apps read too.
pub fn as_file(s: &Skill) -> String {
    read::write(&s.name, format!("{} {}", s.about, s.when).trim(), &s.words, !s.alone)
}

impl App {
    async fn look_for(&self, l: LookFor) -> Result<Value> {
        let mine = self.store.skills()?;
        if let (Some(name), Some(data)) = (&l.name, &l.data) {
            let data = STANDARD.decode(data).map_err(|_| Problem::new("bad_request"))?;
            let origin = Origin::File { name: name.clone() };
            let file = name.clone();
            let all = tokio::task::spawn_blocking(move || if data.starts_with(b"PK") { bundle::from_zip(&data, false) } else { bundle::from_text(&file, &String::from_utf8_lossy(&data)) });
            let all = all.await.map_err(|e| Problem::new("files").detail(e.to_string()))??;
            let look = self.skills.keep(all.into_iter().map(|o| (o, origin.clone())).collect());
            return Ok(shelf(&look, &mine, &[]));
        }
        let link = fetch::read_link(l.link.as_deref().unwrap_or("")).ok_or_else(|| Problem::new("skill_link"))?;
        let got = fetch::fetch(&self.skills.web, &link).await?;
        let meant: Vec<String> = bundle::meant(&got.all, &got.path, &got.name).iter().map(|o| o.path.clone()).collect();
        if meant.is_empty() {
            return Err(Problem::new("skill_none").app(if got.name.is_empty() { &got.repo } else { &got.name }));
        }
        let named = !got.path.is_empty() || !got.name.is_empty();
        let all: Vec<(Opened, Origin)> = got.all.iter().map(|o| (o.clone(), got.origin(&o.path))).collect();
        // a link to one skill also shows those it can't do without
        let mut show: Vec<String> = meant.clone();
        if named {
            for (o, _) in all.iter().filter(|(o, _)| meant.contains(&o.path)) {
                let more = leads_to(o, &all);
                show.extend(all.iter().filter(|(s, _)| more.contains(&s.read.name) && !meant.contains(&s.path)).map(|(s, _)| s.path.clone()));
            }
        }
        let mut kept: Vec<(Opened, Origin)> = all.into_iter().filter(|(o, _)| show.contains(&o.path)).collect();
        kept.sort_by_key(|(o, _)| !meant.contains(&o.path));
        let look = self.skills.keep(kept);
        Ok(shelf(&look, &mine, &meant))
    }

    /// One that was looked at, complete.
    fn found(&self, f: Found) -> Result<Value> {
        if f.look == READY {
            let r = ready::all().get(f.n).ok_or_else(|| Problem::new("not_found"))?;
            return Ok(json!({ "words": r.skill.read.words, "short": r.short, "files": texts(&r.skill.files) }));
        }
        let look = self.skills.look(&f.look)?;
        let (o, _) = look.all.get(f.n).ok_or_else(|| Problem::new("not_found"))?;
        Ok(json!({ "words": o.read.words, "files": texts(&o.files) }))
    }

    fn get_skills(&self, g: Get) -> Result<Value> {
        let look = if g.look == READY { None } else { Some(self.skills.look(&g.look)?) };
        let one = |n: &usize| match &look {
            None => ready::all().get(*n).map(Ready::to_save),
            Some(l) => l.all.get(*n).map(|(o, origin)| made(o, origin.clone())),
        };
        let new: Vec<NewSkill> = g.all.iter().map(|n| one(n).ok_or_else(|| Problem::new("not_found"))).collect::<Result<_>>()?;
        if let (Some(id), [new]) = (&g.instead, new.as_slice()) {
            let old = self.store.skill(id)?;
            // the command the person knows stays
            return answer(vec![self.store.rewrite_skill(id, &NewSkill { name: old.name, ..new.clone() })?]);
        }
        answer(self.store.add_skills(&new)?)
    }

    /// Whether there is a newer one where a skill came from, and what is different. Nothing changes.
    async fn newer(&self, id: &str) -> Result<Value> {
        let s = self.store.skill(id)?;
        let differs = |new: &str| {
            let (diff, added, removed) = crate::agent::full_difference(&s.words, new);
            json!({ "diff": diff, "added": added, "removed": removed })
        };
        match &s.origin {
            Origin::Ready => {
                let found = ready::all().iter().position(|r| r.entry.name == s.name).filter(|n| !ready::all()[*n].is_same(&s));
                Ok(found.map_or(Value::Null, |n| json!({ "look": READY, "n": n, "change": differs(&ready::all()[n].skill.read.words) })))
            }
            Origin::Github { repo, path, version, branch } => {
                if fetch::newest(&self.skills.web, repo, branch).await? == *version {
                    return Ok(Value::Null);
                }
                let place = format!("{}/{path}", if branch.is_empty() { "HEAD" } else { branch });
                let got = fetch::fetch(&self.skills.web, &fetch::Link { repo: repo.clone(), place, name: String::new() }).await?;
                let Some(o) = got.all.iter().find(|o| o.path == *path) else { return Err(Problem::new("skill_gone")) };
                let had = self.store.skill_files(id)?;
                if o.read.words == s.words && o.files == had {
                    return Ok(Value::Null);
                }
                let changed: Vec<&String> = o.files.iter().filter(|f| !had.contains(f)).map(|f| &f.0).chain(had.iter().map(|f| &f.0).filter(|n| !o.files.iter().any(|f| f.0 == **n))).collect();
                let c = check(&o.read, &o.files);
                let look = self.skills.keep(vec![(o.clone(), got.origin(path))]);
                Ok(json!({ "look": look.id, "n": 0, "change": differs(&o.read.words), "files": changed, "alarms": c.alarms }))
            }
            _ => Ok(Value::Null),
        }
    }

    /// Everything of a skill that is saved.
    fn whole(&self, id: &str) -> Result<Value> {
        let s = self.store.skill(id)?;
        let files = self.store.skill_files(id)?;
        let read = read::Read { name: s.name.clone(), about: s.about.clone(), when: s.when.clone(), words: s.words.clone(), ..Default::default() };
        let c = check(&read, &files);
        let file = as_file(&s);
        Ok(json!({ "skill": s, "words": s.words, "short": s.short, "files": texts(&files), "notes": c.notes, "alarms": c.alarms, "file": file }))
    }

    pub(crate) async fn skill_call(&self, name: &str, args: Value) -> Result<Value> {
        let store = &self.store;
        match name {
            "skills" => answer(store.skills()?),
            "skill" => self.whole(&given::<Id>(args)?.id),
            "skill_file" => {
                let f: FileOf = given(args)?;
                answer(STANDARD.encode(store.skill_file(&f.id, &f.name)?))
            }
            "change_skill" => {
                let c: Change = given(args)?;
                answer(store.change_skill(&c.id, &c.change)?)
            }
            "delete_skill" => answer(store.delete_skill(&given::<Id>(args)?.id)?),
            "skill_shelf" => Ok(ready_shelf(&store.skills()?)),
            "look_for_skills" => self.look_for(given(args)?).await,
            "found_skill" => self.found(given(args)?),
            "get_skills" => self.get_skills(given(args)?),
            "newer_skill" => self.newer(&given::<Id>(args)?.id).await,
            "write_skill" => self.write_skill(given(args)?),
            "drop_skill_draft" => self.drop_draft(&given::<Id>(args)?.id),
            _ => Err(Problem::new("bad_request").detail(name)),
        }
    }
}

/// `meant` are those the person asked for. The others are what those need.
fn shelf(look: &Look, mine: &[Skill], meant: &[String]) -> Value {
    let lines: Vec<Value> = look.all.iter().map(|(o, origin)| {
        let c = check(&o.read, &o.files);
        let mut v = line(o, &c, &made_by(o, origin), mine, origin);
        v["leads"] = json!(leads_to(o, &look.all));
        v["also"] = json!(!meant.is_empty() && !meant.contains(&o.path));
        v
    }).collect();
    json!({ "look": look.id, "from": look.all.first().map(|(_, o)| o), "skills": lines })
}

fn made_by(o: &Opened, origin: &Origin) -> String {
    made(&Opened { files: vec![], ..o.clone() }, origin.clone()).maker
}

fn ready_shelf(mine: &[Skill]) -> Value {
    let lines: Vec<Value> = ready::all().iter().map(|r| {
        let (e, notes) = (&r.entry, check::needs(&r.skill.read, &r.skill.files).1);
        let mut v = line(&r.skill, &Check { needs: e.needs, notes, alarms: vec![] }, &e.maker, mine, &Origin::Ready);
        (v["about"], v["when"], v["alone"], v["icon"]) = (json!(e.about), json!(e.when), json!(e.alone), json!(e.icon));
        v
    }).collect();
    json!({ "look": READY, "from": Origin::Ready, "skills": lines })
}
