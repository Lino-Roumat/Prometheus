//! Keeps a build as it is now, and puts it back when what came after was worse. See core/src/plan.

use super::look::walk;
use super::pages::matters;
use super::place::{is_secret, slashes};
use super::session::{exists, Session};
use super::text::Text;
use crate::plan::open;
use crate::tools::{At, Reply, StepState};
use regex::Regex;
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::sync::{Arc, LazyLock};

/// The files a page is made of, with their words.
pub type Files = BTreeMap<String, String>;

/// A folder with more in it is no game that was just made.
const MOST: usize = 300;
const BIGGEST: usize = 6 << 20;

impl Session {
    /// None when there is too much to keep.
    pub fn keep(&self) -> Option<Files> {
        let mut out = Files::new();
        let mut size = 0;
        for (path, _) in walk(&self.folder.root, Some(6)).filter(|(_, dir)| !dir) {
            let name = slashes(path.strip_prefix(&self.folder.root).ok()?);
            if !matters(&name) || is_secret(&name) {
                continue;
            }
            let Ok(text) = Text::read(&path, &name) else { continue };
            size += text.words.len();
            if out.len() == MOST || size > BIGGEST {
                return None;
            }
            out.insert(name, text.words);
        }
        Some(out)
    }

    /// Only touches what this answer wrote since. False when nothing was put back.
    pub async fn put_back(self: &Arc<Self>, files: Files, chat: &str, message: &str) -> bool {
        let at = At { round: 0, chat_id: chat, message_id: message, room: 0, show: &|_| {}, ask: &|_| Box::pin(async { Reply::default() }) };
        let Some(now) = self.keep() else { return false };
        let nothing = json!({});
        let done = self.change(&nothing, &at, move |s, state| {
            for (name, words) in &files {
                if now.get(name) == Some(words) {
                    continue;
                }
                let place = s.folder.find(name)?;
                if !place.inside {
                    continue;
                }
                let text = Text::read(&place.path, name).map_or_else(|_| Text::new(words), |t| t.with(words.clone()));
                text.write(&place.path, name)?;
                state.made.remove(name);
                // it has to read them again before it changes them
                state.seen.remove(name);
            }
            for name in now.keys().filter(|n| !files.contains_key(*n)) {
                let place = s.folder.find(name)?;
                if place.inside && exists(&place.path) && super::change::ours(state, name, &place.path) {
                    fs::remove_file(&place.path).map_err(|e| e.to_string())?;
                    state.made.remove(name);
                    state.seen.remove(name);
                }
            }
            Ok((String::new(), json!({})))
        });
        done.await.state == StepState::Done
    }

    /// A page of the folder with the scripts and styles it uses, for whoever reads all of it at once.
    pub fn whole(&self, page: &str) -> Option<(String, String)> {
        static BESIDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)(?:<script\b[^>]*?\bsrc|<link\b[^>]*?\bhref)\s*=\s*["']?([^"'\s>?#]+)"#).unwrap());
        let place = self.folder.find(page).ok().filter(|p| p.inside)?;
        let html = Text::read(&place.path, page).ok()?.words;
        let folder = page.rsplit_once('/').map_or(String::new(), |(f, _)| format!("{f}/"));
        let mut all = open::page_read(&html);
        for c in BESIDE.captures_iter(&html) {
            let name = format!("{folder}{}", c[1].trim_start_matches("./"));
            // the pieces are ours, and their guides say what they do
            let Some(file) = self.folder.find(&name).ok().filter(|p| p.inside && matters(&p.name) && super::pieces::is(&p.name).is_empty()) else { continue };
            if let Ok(text) = Text::read(&file.path, &name) {
                all.push_str(&format!("\n\n/* {} */\n{}", file.name, open::read(&text.words)));
            }
        }
        Some((html, all))
    }
}
