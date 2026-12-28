//! Tools that change files. Each works on the project as it is, never on what the model remembers of it.

use super::kit;
use super::look::{spec, word};
use super::pages::matters;
use super::place::{is_secret, plain, Place};
use super::session::{exists, Did, Session, State};
use super::show::is_page;
use super::text::{difference, replace, why, Text};
use super::undo::Had;
use crate::events::Event;
use crate::tools::{At, Deed, Outcome, Tool, ToolSpec};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::fs;
use std::sync::Arc;

/// Files outside the project are not part of the copy, so there the change is made without one.
async fn apply(session: &Arc<Session>, asked: &str, place: Place, shown: &Value, at: &At<'_>, how: impl FnOnce(&Session, &mut State, &Place) -> Did + Send + 'static) -> Outcome {
    let asked = asked.to_string();
    let how = move |s: &Session, state: &mut State, place: &Place| {
        s.folder.still(&asked, place)?;
        how(s, state, place)
    };
    if place.inside {
        return session.change(shown, at, move |s, state| how(s, state, &place)).await;
    }
    let me = session.clone();
    let did = tokio::task::spawn_blocking(move || how(&me, &mut me.state(), &place)).await;
    match did.unwrap_or_else(|e| Err(format!("This failed inside Prometheus: {e}"))) {
        Ok((said, shown)) => Outcome::done(said, shown),
        Err(e) => Outcome::failed(e, shown.clone()),
    }
}

/// Saves new words and says what is different.
fn save(s: &Session, place: &Place, old: Option<&Text>, new: String, state: &mut State, known: bool) -> Did {
    let before = old.map_or("", |t| t.words.as_str());
    let (diff, added, removed) = difference(before, &new);
    let file = old.map_or_else(|| Text::new(&new), |t| t.with(new.clone()));
    file.write(&place.path, &place.name)?;
    if old.is_none() {
        state.made.insert(place.name.clone());
    }
    if place.inside && known {
        state.seen.insert(place.name.clone(), super::seen::Seen::written(&file.words));
    } else {
        state.seen.remove(&place.name);
    }
    if place.inside && matters(&place.name) {
        state.untried.insert(place.name.clone());
    }
    let kind = if old.is_none() { "new" } else { "changed" };
    let shown = json!({ "path": place.name, "kind": kind, "added": added, "removed": removed, "diff": diff });
    let mut said = format!("{} {}: {added} lines added, {removed} removed.", if old.is_none() { "Made" } else { "Changed" }, place.name);
    match kit::beside(&s.folder, &s.screen, place, &file.words) {
        Ok(all) => for file in all {
            let what = if file.name.ends_with("game-kit.js") { "the kit and Phaser 4" } else { "the ready pictures" };
            said.push_str(&format!(" {} was put beside it: {what}, ready to use. Leave that file as it is.", file.name));
            state.made.insert(file.name);
        },
        Err(why) => said.push_str(&format!(" {why}")),
    }
    Ok((said, shown))
}

pub struct EditFile(pub Arc<Session>);

#[async_trait]
impl Tool for EditFile {
    fn deed(&self) -> Deed {
        Deed::Made
    }
    fn spec(&self) -> ToolSpec {
        let inputs = json!({
            "path": { "type": "string" },
            "old_text": { "type": "string", "description": "The exact lines to replace, with enough around them that only one place fits" },
            "new_text": { "type": "string" },
            "every": { "type": "boolean", "description": "True to replace it everywhere in the file" },
        });
        spec("edit_file", "Changes a part of a file you have read.", inputs, &["path", "old_text", "new_text"])
    }
    fn starting(&self, inputs: &Value) -> Value {
        json!({ "path": word(inputs, "path") })
    }
    async fn run(&self, inputs: Value, at: &At<'_>) -> Outcome {
        let shown = self.starting(&inputs);
        if word(&inputs, "path").is_empty() {
            return Outcome::failed("Give the path of the file.", shown);
        }
        let text = |name: &str| inputs[name].as_str().map(String::from);
        let (Some(old), Some(new)) = (text("old_text"), text("new_text")) else {
            return Outcome::failed("Give old_text and new_text.", shown);
        };
        let place = match self.0.open_to_change(word(&inputs, "path"), difference(&old, &new).0, &shown, at).await {
            Ok(p) => p,
            Err(end) => return end,
        };
        let every = inputs["every"] == true || inputs["every"] == "true";
        let round = at.round;
        apply(&self.0, word(&inputs, "path"), place, &shown, at, move |s, state, place| {
            let file = Text::read(&place.path, &place.name)?;
            let (words, times) = replace(&file.words, &old, &new, every)?;
            let known = state.seen.get(&place.name).is_some_and(|k| k.knows(&file.words, round));
            let (said, shown) = save(s, place, Some(&file), words, state, known)?;
            Ok((if times > 1 { format!("{said} It was there {times} times.") } else { said }, shown))
        })
        .await
    }
}

pub struct WriteFile(pub Arc<Session>);

#[async_trait]
impl Tool for WriteFile {
    fn deed(&self) -> Deed {
        Deed::Made
    }
    fn spec(&self) -> ToolSpec {
        let inputs = json!({
            "path": { "type": "string" },
            "text": { "type": "string" },
            "add": { "type": "boolean", "description": "True to add the text at the end of the file" },
        });
        spec("write_file", "Makes a new file, or replaces all of one. Change a part with edit_file. Write more than about 300 lines in parts: the first normally, the others with add.", inputs, &["path", "text"])
    }
    fn writes_files(&self) -> bool {
        true
    }
    fn starting(&self, inputs: &Value) -> Value {
        json!({ "path": word(inputs, "path") })
    }
    async fn run(&self, inputs: Value, at: &At<'_>) -> Outcome {
        let shown = self.starting(&inputs);
        let Some(text) = inputs["text"].as_str().map(|t| t.replace("\r\n", "\n")).filter(|_| !word(&inputs, "path").is_empty()) else {
            return Outcome::failed("Give the path and the text.", shown);
        };
        let add = inputs["add"] == true || inputs["add"] == "true";
        let place = match self.0.open_to_change(word(&inputs, "path"), difference("", &text).0, &shown, at).await {
            Ok(p) => p,
            Err(end) => return end,
        };
        let round = at.round;
        apply(&self.0, word(&inputs, "path"), place, &shown, at, move |s, state, place| {
            if !exists(&place.path) {
                return save(s, place, None, text, state, true);
            }
            let old = Text::read(&place.path, &place.name)?;
            let known = old.words.is_empty() || state.seen.get(&place.name).is_some_and(|k| k.knows(&old.words, round));
            if add {
                let between = if old.words.is_empty() || old.words.ends_with('\n') || text.starts_with('\n') { "" } else { "\n" };
                return save(s, place, Some(&old), format!("{}{between}{text}", old.words), state, known);
            }
            if old.words == text {
                return Ok((format!("Nothing changed: {} already holds exactly this. If you wanted to add something, your text didn't have it.", place.name), json!({ "path": place.name, "kind": "same" })));
            }
            if place.inside && !known {
                return Err(format!("{} already exists, and you don't know what is in it now. Read it first, including every part of the current file, or use edit_file for a targeted change.", place.name));
            }
            save(s, place, Some(&old), text, state, true)
        })
        .await
    }

    async fn ended(&self, message_id: &str) {
        if let Err(problem) = self.0.end(message_id).await {
            (self.0.tell)(Event::Problem { problem });
        }
    }
}

pub struct Delete(pub Arc<Session>);

#[async_trait]
impl Tool for Delete {
    fn deed(&self) -> Deed {
        Deed::Made
    }
    fn spec(&self) -> ToolSpec {
        let inputs = json!({
            "path": { "type": "string" },
            "why": { "type": "string", "description": "In a few plain words for the person" },
        });
        spec("delete", "Deletes a file or a whole folder. The person is asked first, unless you made it.", inputs, &["path", "why"])
    }
    fn starting(&self, inputs: &Value) -> Value {
        json!({ "path": word(inputs, "path"), "why": word(inputs, "why") })
    }
    async fn run(&self, inputs: Value, at: &At<'_>) -> Outcome {
        let shown = self.starting(&inputs);
        let asked = word(&inputs, "path");
        if asked.is_empty() {
            return Outcome::failed("Give the path to delete.", shown);
        }
        let place = match self.0.folder.find(asked) {
            Ok(p) => p,
            Err(e) => return Outcome::failed(e, shown),
        };
        if !place.inside {
            return Outcome::failed("Only files of the project can be deleted.", shown);
        }
        if place.name == "." || place.name == ".git" || place.name.starts_with(".git/") {
            return Outcome::failed("The project itself and its git history can't be deleted.", shown);
        }
        // The path as asked, not where a link leads: deleting a link must not delete what it points to.
        let path = self.0.folder.root.join(asked.replace('\\', "/"));
        if !exists(&path) {
            return Outcome::failed(format!("{asked} does not exist."), shown);
        }
        // the copy comes first, because only it knows what was there before
        let name = place.name.clone();
        let looked = self.0.change(&shown, at, move |s, state| {
            let had = state.task.as_ref().map_or(Ok(Had::NotCopied), |t| s.undo.had(t, &name)).map_err(|p| p.code)?;
            let made = had == Had::Nothing || s.store.made_by_answer(&plain(&s.folder.root), &name).unwrap_or(false);
            Ok((String::new(), json!({ "ask": !made, "safe": had != Had::NotCopied })))
        });
        let looked = looked.await;
        if looked.state != crate::tools::StepState::Done {
            return looked;
        }
        if looked.shown["ask"] == true {
            let mut question = shown.clone();
            let folder = path.is_dir() && !path.is_symlink();
            question["ask"] = json!({ "what": "delete", "path": place.name, "folder": folder, "undo": looked.shown["safe"], "secret": is_secret(&place.name) });
            let reply = at.ask(question).await;
            if !reply.yes {
                return Outcome::refused(&reply, shown);
            }
        }
        let copied = looked.shown["copied"].clone();
        let asked = asked.to_string();
        self.0.change(&shown, at, move |s, state| {
            s.folder.still(&asked, &place)?;
            let about = fs::symlink_metadata(&path).map_err(|e| why(&place.name, &e))?;
            let gone = match (about.is_symlink(), about.is_dir()) {
                (true, _) => fs::remove_file(&path).or_else(|_| fs::remove_dir(&path)),
                (_, true) => fs::remove_dir_all(&path),
                _ => fs::remove_file(&path),
            };
            gone.map_err(|e| why(&place.name, &e))?;
            state.seen.remove(&place.name);
            if is_page(&place.name) {
                state.untried.remove(&place.name);
                state.checks.remove(&place.name);
            } else if matters(&place.name) {
                state.untried.insert(place.name.clone());
            }
            Ok((format!("Deleted {}.", place.name), json!({ "path": place.name, "kind": "deleted", "copied": copied })))
        })
        .await
    }
}
