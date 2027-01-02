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
    #[serde(default)]
    summary: bool,
    /// Only what was made in this project.
    project_id: Option<String>,
    /// A cheap freshness check for a completed inventory, not a rescan.
    #[serde(default)]
    revision_only: bool,
    /// The model already has project files as tools; it only needs Crafts from chats.
    #[serde(default)]
    chat_crafts_only: bool,
}

/// What a screen found, for a model that asked.
#[derive(Deserialize)]
struct Found {
    ask: String,
    all: Vec<Creation>,
    /// A current screen attaches the exact catalog revision so a concurrent
    /// deletion or edit cannot supply a known obsolete inventory.
    revision: Option<String>,
}

/// What went wrong in the pages a screen opened. None when there was nothing to open.
#[derive(Deserialize)]
struct Tried {
    ask: String,
    trouble: Option<Vec<String>>,
}

/// The pages of an answer, as a screen put them together.
#[derive(Deserialize)]
struct Pages {
    ask: String,
    pages: Vec<crate::eyes::MadePage>,
}

/// The same for a page that was opened by itself.
#[derive(Deserialize)]
struct PageTried {
    ask: String,
    /// None when it only says that it will.
    tried: Option<crate::eyes::Tried>,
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
                if f.revision_only {
                    return answer(store.maker_revision()?);
                }
                if f.chat_crafts_only && f.summary && f.project_id.is_some() {
                    return answer(store.chat_maker_page(f.from, f.project_id.as_deref().unwrap_or_default())?);
                }
                if f.summary {
                    answer(store.maker_page(f.from, f.project_id.as_deref(), true)?)
                } else {
                    answer(store.makers(f.from, f.project_id.as_deref())?)
                }
            }
            "creations_found" => {
                let f: Found = given(args)?;
                if let Some(revision) = &f.revision {
                    if &store.maker_revision()? != revision {
                        return Ok(Value::Bool(false));
                    }
                }
                self.answers.creations.answer(&f.ask, f.all);
                Ok(if f.revision.is_some() { Value::Bool(true) } else { Value::Null })
            }
            "creation_tried" => {
                let t: Tried = given(args)?;
                self.answers.opened.answer(&t.ask, t.trouble);
                Ok(Value::Null)
            }
            "creation_pages" => {
                let p: Pages = given(args)?;
                self.answers.made.answer(&p.ask, p.pages);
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
