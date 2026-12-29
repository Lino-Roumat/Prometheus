//! Something new in Prometheus: a conversation, a project, a file of a project or a fact to remember.

use super::back::Back;
use super::{broke, finish, kind, with, Did, Inside};
use crate::chat::first_title;
use crate::events::Event;
use crate::store::{new_id, now, FileInfo, Kind, Memory, NewAnswer, NewChat, NewFile, NewQuestion, ProjectChange, ASKED};
use crate::threads::{asks::Deed, told};
use crate::tools::{At, Next, Outcome, Tool, ToolSpec};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::sync::atomic::Ordering;
use std::sync::Arc;

/// Memory is the last, because it is left out where it works by itself.
const KINDS: [&str; 5] = ["conversation", "project", "file", "skill", "memory"];
/// The conversations one answer may begin. Each one keeps the model busy.
const MOST: usize = 8;
const REMEMBERED: &str = "It is remembered.";

/// How people ask for a file in a project, in the languages Prometheus is used in most. Anybody else's words only
/// cost the model a second call.
const SAVING: [&str; 21] = [
    "save", "add", "file", "project", "enregistr", "sauveg", "ajout", "fichier", "projet", "speicher", "hinzu", "datei", "projekt", "guarda", "añad", "archivo", "proyecto", "salva", "aggiung", "progetto", "arquivo",
];
const UNASKED: &str = "Nothing was added. The person did not ask for a file in the project. Write all of it into your answer, in a code block that begins with ``` and the language: they see it there, and it is kept by itself. Only if they did ask to save it in the project, call this again.";

fn asks_to_save(question: &str) -> bool {
    let said = question.to_lowercase();
    said.split(|c: char| !c.is_alphanumeric()).any(|w| SAVING.iter().any(|s| w.starts_with(s)))
}

pub struct Add(pub Arc<Inside>);

fn word<'a>(inputs: &'a Value, name: &str) -> &'a str {
    inputs[name].as_str().unwrap_or("").trim()
}

impl Add {
    async fn conversation(&self, inputs: &Value, shown: &Value, at: &At<'_>) -> Result<Did, Outcome> {
        let me = &self.0;
        let text = word(inputs, "text");
        if text.is_empty() {
            return Ok(Err("Give the first message in \"text\". It is answered there right away.".into()));
        }
        let project = match self.place(inputs) {
            Ok(p) => p,
            Err(said) => return Ok(Err(said)),
        };
        let model = match me.find_model(word(inputs, "model")).await {
            Ok(m) => m,
            Err(said) => return Ok(Err(said)),
        };
        if me.begun.fetch_add(1, Ordering::Relaxed) >= MOST {
            return Ok(Err(format!("{MOST} conversations at once is the most. Say that more can follow.")));
        }
        let first = with(shown, json!({ "text": text }));
        if me.leaves(&model) {
            // it shows the first message too, so one question is enough
            me.may_leave(&model, &first, at).await?;
        } else if me.store().asks().map_or(true, |a| a.before(Deed::Create)) {
            let place = project.as_deref().and_then(|id| me.store().project(id).ok()).map(|p| p.name);
            me.asks(json!({ "what": "new_chat", "model": model.name, "project": place }), &first, at).await?;
        }
        let begin = || {
            let store = me.store();
            let _one = me.all.one.lock().unwrap_or_else(|e| e.into_inner());
            let title = Some(word(inputs, "name")).filter(|n| !n.is_empty()).map_or_else(|| first_title(text, None), String::from);
            let named = !word(inputs, "name").is_empty();
            let new = NewAnswer { model: &model, effort: &me.effort, web: store.chat(&me.chat)?.web };
            let question = NewQuestion { body: text, written_by: Some(ASKED), ..NewQuestion::default() };
            let (id, answer) = store.start_chat(&NewChat { title: &title, named, project: project.as_deref(), main: false }, &question, &new)?;
            let chat = store.chat(&id)?;
            (me.all.tell)(Event::Chat { chat: chat.clone() });
            me.all.begin(id.clone(), answer, model.clone(), me.effort.clone());
            (me.all.tell)(Event::Begun { chat_id: id });
            Ok(chat)
        };
        Ok(begin().map_err(broke).map(|chat| {
            let shown = with(shown, json!({ "names": [chat.title], "go": { "chat": chat.id } }));
            let said = format!("The conversation \"{}\" has begun. It is answered there, by itself, and its answer doesn't come back here. Tell the person that it is in their list.", chat.title);
            (said, Back::NewChat { original: Some(chat.choices()), id: chat.id }.into(shown))
        }))
    }

    /// The project something goes into: the one named, or the one of this chat. "none" for no project.
    fn place(&self, inputs: &Value) -> Result<Option<String>, String> {
        match word(inputs, "project") {
            "" => Ok(self.0.project.clone()),
            "none" => Ok(None),
            name => self.0.project(name).map(|p| Some(p.id)),
        }
    }

    fn project(&self, inputs: &Value, shown: &Value) -> Did {
        let some = |name: &str| Some(word(inputs, name).to_string()).filter(|t| !t.is_empty());
        let change = ProjectChange { name: some("name"), instructions: some("text"), about: some("about"), ..ProjectChange::default() };
        let Some(name) = &change.name else { return Err("Give the project a name.".into()) };
        let store = self.0.store();
        if store.projects().map_err(broke)?.iter().any(|p| p.name.to_lowercase() == name.to_lowercase()) {
            return Err(format!("There is a project called \"{name}\" already. Change that one, or choose another name."));
        }
        let p = store.new_project(&change).map_err(broke)?;
        let now = super::back::project_as(&p, &change);
        let shown = with(shown, json!({ "names": [p.name], "go": { "project": p.id } }));
        Ok((format!("The project \"{}\" is there. This conversation is not in it, unless the person wants to move it.", p.name), Back::NewProject { id: p.id, now }.into(shown)))
    }

    /// Everything the model wrote in its last answer, for "save that in the project". When `name` says that it is
    /// about the page or the code in there, only that.
    fn last_answer(&self, message: &str, name: &str) -> Result<String, String> {
        let all = self.0.store().history(message, self.0.cloud()).map_err(broke)?;
        let n = all.iter().rposition(|m| m.role == "assistant" && !m.body.trim().is_empty()).ok_or("There is no earlier answer here. Write the words into \"text\".")?;
        Ok(told::file_in(&all[n].body, name).unwrap_or_else(|| told::result(&all[..=n], usize::MAX)))
    }

    fn file(&self, inputs: &Value, shown: &Value, at: &At<'_>) -> Did {
        let (me, store) = (&self.0, self.0.store());
        let project = me.project(word(inputs, "project"))?;
        // a small model puts any page it is asked for into the project, however the words above say not to
        let all = store.history(at.message_id, me.cloud()).map_err(broke)?;
        let asked = all.iter().rfind(|m| m.role == "user").is_some_and(|q| asks_to_save(&q.body));
        if !asked && !me.doubted.swap(true, Ordering::Relaxed) {
            return Err(UNASKED.into());
        }
        let said = word(inputs, "text");
        let words = match said.to_lowercase().trim_matches(['.', '"']) {
            "" => return Err("Give all the words of the file in \"text\", or \"last answer\" for what you answered before this.".into()),
            "last answer" | "the last answer" | "previous answer" | "your last answer" => self.last_answer(at.message_id, word(inputs, "name"))?,
            _ => said.into(),
        };
        let name = free_name(word(inputs, "name"), &project.files);
        let new = NewFile { name: name.clone(), mime: "text/plain".into(), size: words.len() as i64, text: Some(words), data: None, zip: None, follows: false };
        let file = store.add_file(new).map_err(broke)?;
        store.add_project_file(&project.id, &file.id).map_err(broke)?;
        store.made_file(&file.id, &me.chat, !me.cloud()).map_err(broke)?;
        let shown = with(shown, json!({ "names": [name], "place": project.name, "go": { "project": project.id, "file": file.id } }));
        Ok((format!("\"{name}\" is one of the files of the project \"{}\" now. Every conversation there can use it from its next question on.", project.name), Back::NewFile { project: project.id, file: file.id }.into(shown)))
    }

    async fn memory(&self, inputs: &Value, shown: &Value, at: &At<'_>) -> Result<Did, Outcome> {
        // `chat/learn.rs` finds what is worth remembering, and checks it. The model itself would also save that the
        // printer is broken today.
        if self.0.knows_facts() {
            return Ok(Ok(("Nothing to do: what the person says about themselves is remembered by itself after your answer. Go on with your answer.".into(), with(shown, json!({ "same": true })))));
        }
        let (fact, place, known) = match self.fact(inputs) {
            Ok(read) => read,
            Err(said) => return Ok(Err(said)),
        };
        let shown = with(shown, json!({ "names": [fact.text], "place": place }));
        if !known {
            self.0.asks(json!({ "what": "remember" }), &shown, at).await?;
        }
        let save = || {
            self.0.remembered(at.message_id)?;
            if known {
                // word for word what is said below, because a model online may not learn what is known here
                return Ok((REMEMBERED.into(), with(&shown, json!({ "same": true }))));
            }
            self.0.store().put_back(std::slice::from_ref(&fact)).map_err(broke)?;
            Ok((REMEMBERED.into(), Back::Facts { before: vec![], now: Some(fact) }.into(with(&shown, json!({ "go": { "view": "memory" } })))))
        };
        Ok(save())
    }

    /// The fact to save, the project it is about, and whether it is known already.
    fn fact(&self, inputs: &Value) -> Result<(Memory, Option<String>, bool), String> {
        let (me, store) = (&self.0, self.0.store());
        let text = word(inputs, "text").split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() || text.chars().count() > 1000 {
            return Err("Give one fact, in one short sentence.".into());
        }
        if !store.memory_on().map_err(broke)? {
            return Err("Memory is off, so nothing was saved. The person can turn it on in Settings, or ask you to.".into());
        }
        let (kind, project) = match word(inputs, "project") {
            "" | "none" if word(inputs, "name").to_lowercase().contains("answer") => (Kind::Answers, None),
            "" | "none" => (Kind::You, None),
            name => (Kind::Project, Some(me.project(name)?)),
        };
        let (project_id, place) = project.map_or((None, None), |p| (Some(p.id), Some(p.name)));
        let known = store.facts_for(project_id.as_deref()).map_err(broke)?.iter().any(|m| m.text.to_lowercase() == text.to_lowercase());
        Ok((Memory { id: new_id(), kind, project_id, text, chat_id: Some(me.chat.clone()), by_person: false, learned_at: now() }, place, known))
    }
}

/// A name with an ending, that no other file of the project has.
fn free_name(wanted: &str, there: &[FileInfo]) -> String {
    let clean: String = wanted.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c }).take(80).collect();
    let clean = clean.trim().trim_matches('.').trim();
    let (stem, ending) = match clean.rsplit_once('.').filter(|(s, e)| !s.is_empty() && e.len() <= 6 && !e.is_empty() && e.chars().all(char::is_alphanumeric)) {
        Some((stem, ending)) => (stem.to_string(), format!(".{ending}")),
        None if clean.is_empty() => ("Notes".into(), ".md".into()),
        None => (clean.into(), ".md".into()),
    };
    let taken = |name: &str| there.iter().any(|f| f.name.to_lowercase() == name.to_lowercase());
    (1..).map(|n| if n == 1 { format!("{stem}{ending}") } else { format!("{stem} ({n}){ending}") }).find(|n| !taken(n)).unwrap()
}

#[async_trait]
impl Tool for Add {
    fn spec(&self) -> ToolSpec {
        let own = self.0.knows_facts();
        let or = |words: &str| if own { String::new() } else { words.to_string() };
        ToolSpec {
            name: super::ADD,
            about: format!("Makes something new in Prometheus when the person asks for it. conversation: a new one in their list, which is answered there by itself. project: an empty one. file: a text file in a project, only when the person asks to save it there. Otherwise write it in your answer. skill: a way of doing one kind of task that the person wants to keep, such as when they say \"save this as a skill\". They see it first and save it themselves.{}", or(" memory: a fact to remember in every conversation.")),
            inputs: json!({ "type": "object", "properties": {
                "what": { "type": "string", "enum": if own { &KINDS[..4] } else { &KINDS[..] } },
                "name": { "type": "string", "description": format!("What it is called.{}", or(" Leave out for memory.")) },
                "text": { "type": "string", "description": format!("conversation: its first message, complete, because nothing from here is known there. project: its instructions, if any. file: all of its words, or just \"last answer\" for what you answered before. skill: how to do it, step by step, for somebody who knows nothing of this conversation. Leave out names, dates and places that only count today.{}", or(" memory: the fact in one sentence, with \"you\" for the person.")) },
                "about": { "type": "string", "description": "project: what it is about, in one line. skill: when to use it, one sentence that begins with \"Use when\"" },
                "project": { "type": "string", "description": format!("The project it goes into. Leave out for the one of this conversation.{}", or(" memory: only for a fact about one project.")) },
                "model": { "type": "string", "description": "conversation: only when the person named one" }
            }, "required": ["what"] }),
        }
    }

    fn starting(&self, inputs: &Value) -> Value {
        json!({ "did": "add", "what": kind(inputs, &KINDS), "names": [word(inputs, if kind(inputs, &KINDS) == Some("memory") { "text" } else { "name" })] })
    }

    async fn run(&self, inputs: Value, at: &At<'_>) -> Outcome {
        let shown = self.starting(&inputs);
        let did = match kind(&inputs, &KINDS) {
            Some(what @ ("conversation" | "memory")) => {
                let did = if what == "memory" { self.memory(&inputs, &shown, at).await } else { self.conversation(&inputs, &shown, at).await };
                match did {
                    Ok(did) => did,
                    Err(refused) => return refused,
                }
            }
            Some("project") => self.project(&inputs, &shown),
            Some("file") => self.file(&inputs, &shown, at),
            Some("skill") => {
                let did = self.0.draft_skill(word(&inputs, "name"), word(&inputs, "about"), word(&inputs, "text"), &shown);
                // they read and decide, and nobody waits for that
                let next = if did.is_ok() { Next::Over } else { Next::GoOn };
                return finish(did, shown).next(next);
            }
            _ => Err(format!("Say what to add: {}.", KINDS.join(", "))),
        };
        self.0.tell();
        finish(did, shown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_words_about_saving_ask_for_a_file() {
        for asked in ["Save that in the project", "add a todo.md", "Mets ça dans le projet", "Ajoute-le aux fichiers", "Speichere das"] {
            assert!(asks_to_save(asked), "{asked}");
        }
        for not in ["Make a small web page about my garden", "Create a python script", "Fais une page web", "yes"] {
            assert!(!asks_to_save(not), "{not}");
        }
    }

    #[test]
    fn files_get_a_name_of_their_own() {
        let there: Vec<FileInfo> = ["Notes.md", "plan.txt"].iter().map(|n| FileInfo { id: String::new(), name: n.to_string(), kind: "text".into(), size: 1, ..FileInfo::default() }).collect();
        for (wanted, name) in [("notes", "notes (2).md"), ("plan.txt", "plan (2).txt"), ("Ship: log?", "Ship  log.md"), ("", "Notes (2).md"), ("v1.2 ideas", "v1.2 ideas.md"), ("a.py", "a.py")] {
            assert_eq!(free_name(wanted, &there), name);
        }
    }
}
