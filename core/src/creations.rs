//! What the screen can ask about the things models made. Part of `call`, see calls.rs.

use crate::calls::{answer, given, Id};
use crate::inside::creations::Creation;
use crate::problem::{Problem, Result};
use crate::store::CreationMark;
use crate::App;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct From {
    from: usize,
    /// Only what was made in this project.
    project_id: Option<String>,
}

/// What a screen found, for a model that asked.
#[derive(Deserialize)]
struct Found {
    ask: String,
    all: Vec<Creation>,
}

/// What went wrong in the pages a screen opened. None when there was nothing to open.
#[derive(Deserialize)]
struct Tried {
    ask: String,
    trouble: Option<Vec<String>>,
}

/// The same for a page of a project's folder.
#[derive(Deserialize)]
struct PageTried {
    ask: String,
    /// None when it only says that it will.
    tried: Option<crate::agent::Tried>,
}

/// And for the game of a chat.
#[derive(Deserialize)]
struct GameTried {
    ask: String,
    #[serde(flatten)]
    played: crate::games::Played,
}

/// A page that goes to somebody else as one file.
#[derive(Deserialize)]
#[serde(untagged)]
enum Shared {
    /// What an answer offered to open, in the folder of its project.
    App { step: String },
    /// From a chat, with the marks of its libraries.
    Page { marks: String, html: String },
}

/// Pictures that a page calls by the names they had when the person gave them to the chat.
#[derive(Deserialize)]
struct Named {
    /// The message with the page.
    id: String,
    names: Vec<String>,
}

#[derive(Deserialize)]
struct Keep {
    id: String,
    changes: BTreeMap<String, Option<String>>,
}

#[derive(Deserialize)]
struct Mark {
    id: String,
    #[serde(flatten)]
    mark: CreationMark,
}

impl App {
    pub(crate) fn creation_call(&self, name: &str, args: Value) -> Result<Value> {
        let store = &self.store;
        match name {
            "creations" => {
                let f: From = given(args)?;
                answer(store.makers(f.from, f.project_id.as_deref())?)
            }
            "creations_found" => {
                let f: Found = given(args)?;
                self.answers.creations.answer(&f.ask, f.all);
                Ok(Value::Null)
            }
            "creation_tried" => {
                let t: Tried = given(args)?;
                self.answers.opened.answer(&t.ask, t.trouble);
                Ok(Value::Null)
            }
            "page_tried" => {
                let t: PageTried = given(args)?;
                match t.tried {
                    Some(tried) => self.agent.pages.tried(&t.ask, tried),
                    None => self.agent.pages.heard(&t.ask),
                }
                Ok(Value::Null)
            }
            "game_tried" => {
                let t: GameTried = given(args)?;
                self.answers.games.answer(&t.ask, t.played);
                Ok(Value::Null)
            }
            "creation_share" => answer(match given(args)? {
                Shared::App { step } => self.agent.apps.share(&step)?,
                Shared::Page { marks, html } => crate::games::share::page(&marks, &html, &*self.parts),
            }),
            "creation_pictures" => {
                let n: Named = given(args)?;
                let mut found = BTreeMap::new();
                for f in store.messages(&store.message(&n.id)?.chat_id)?.iter().rev().filter(|m| m.role == "user").flat_map(|m| &m.files).filter(|f| f.kind == "image") {
                    if n.names.contains(&f.name) && !found.contains_key(&f.name) {
                        found.insert(f.name.clone(), store.picture(&f.id)?);
                    }
                }
                answer(found)
            }
            "creation_mark" => {
                let m: Mark = given(args)?;
                answer(store.mark_creation(&m.id, &m.mark)?)
            }
            "creation_kept" => answer(store.kept(&given::<Id>(args)?.id)?),
            "creation_keep" => {
                let k: Keep = given(args)?;
                answer(store.keep(&k.id, &k.changes)?)
            }
            "creation_forget" => answer(store.forget_kept(&given::<Id>(args)?.id)?),
            _ => Err(Problem::new("bad_request").detail(name)),
        }
    }
}
