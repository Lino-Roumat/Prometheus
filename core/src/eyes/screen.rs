//! Opening a page on a screen. Whether a page or a game works can't be seen from reading it, so a screen opens it where
//! nobody sees it, presses its buttons and keys or plays it as a model says, and tells what went wrong. Of a game it
//! also takes pictures. It runs in the seal of `core/src/preview.rs`, see `src/panel/tryOut.ts`.

use crate::events::{Event, Tell};
use crate::preview::Beside;
use crate::screens::Screens;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// It takes some seconds, or longer while the window is not in view.
const PATIENCE: Duration = Duration::from_secs(90);
/// A screen that is there says at once that it will.
const HEARD: Duration = Duration::from_secs(5);
/// Pictures of one page, and how large each may be. The page is written by a model, so it could send anything.
const SHOTS: usize = 3;
const LARGEST: usize = 400_000;

/// What a screen found out about a page.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Tried {
    pub trouble: Vec<String>,
    /// What it wanted from the internet, which is closed there.
    pub blocked: Vec<String>,
    /// The words on it at the end.
    pub seen: String,
    /// Whether its drawings changed at the end. None when it has none that can be compared.
    pub moves: Option<bool>,
    /// What the model's script gave back, or why it broke off.
    pub returned: Option<String>,
    pub broke: Option<String>,
    /// What was measured in the pictures of a game, such as words that nobody can read.
    pub wrong: Vec<String>,
    /// Those pictures, in the order they were taken.
    pub shots: Vec<String>,
    /// What the page kept to find it again later.
    pub kept: BTreeMap<String, String>,
}

impl Tried {
    pub fn well(&self) -> bool {
        self.trouble.is_empty() && self.broke.is_none() && self.wrong.is_empty()
    }

    /// Everything that has to be repaired.
    pub fn problems(&self) -> Vec<&String> {
        self.trouble.iter().chain(&self.broke).chain(&self.wrong).collect()
    }

    pub fn pictures(&self) -> Vec<Vec<u8>> {
        self.shots.iter().filter_map(|s| jpeg(s)).take(SHOTS).collect()
    }
}

fn jpeg(shot: &str) -> Option<Vec<u8>> {
    let data = shot.strip_prefix("data:image/jpeg;base64,").filter(|d| d.len() < LARGEST)?;
    STANDARD.decode(data).ok().filter(|d| d.starts_with(&[0xff, 0xd8]))
}

/// The pages that are being tried.
#[derive(Default)]
pub struct Pages {
    screens: Screens<Tried>,
    now: Mutex<HashMap<String, Trying>>,
}

struct Trying {
    /// The folder of the page, when it is in one.
    beside: Option<Arc<Beside>>,
    heard: Arc<AtomicBool>,
}

/// A page to open.
pub struct Page {
    pub html: String,
    pub beside: Option<Beside>,
    pub script: Option<String>,
}

impl Pages {
    fn now(&self) -> MutexGuard<'_, HashMap<String, Trying>> {
        self.now.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn beside(&self, ask: &str) -> Option<Arc<Beside>> {
        self.now().get(ask)?.beside.clone()
    }

    /// A screen has heard it, and opens the page as soon as it can.
    pub fn heard(&self, ask: &str) {
        if let Some(t) = self.now().get(ask) {
            t.heard.store(true, SeqCst);
        }
    }

    pub fn tried(&self, ask: &str, tried: Tried) {
        self.screens.answer(ask, tried);
    }

    /// None when no screen could open it.
    pub async fn open(&self, tell: &Tell, page: Page) -> Option<Tried> {
        self.ask(tell, page, None).await
    }

    /// Only does what the script says, without pictures. The page finds what it `kept` before.
    pub async fn check(&self, tell: &Tell, page: Page, kept: BTreeMap<String, String>) -> Option<Tried> {
        self.ask(tell, page, Some(kept)).await
    }

    async fn ask(&self, tell: &Tell, page: Page, kept: Option<BTreeMap<String, String>>) -> Option<Tried> {
        /// Closes the folder again, also when the person presses Stop meanwhile.
        struct Open<'a>(&'a Pages, String);
        impl Drop for Open<'_> {
            fn drop(&mut self) {
                self.0.now().remove(&self.1);
            }
        }
        let Page { html, beside, script } = page;
        let (beside, heard) = (beside.map(Arc::new), Arc::new(AtomicBool::new(false)));
        let mut open = None;
        let event = |ask: String| {
            let in_folder = beside.is_some();
            self.now().insert(ask.clone(), Trying { beside, heard: heard.clone() });
            open = Some(Open(self, ask.clone()));
            Event::TryPage { ask, html, script, beside: in_folder, kept }
        };
        let nobody = async {
            tokio::time::sleep(HEARD).await;
            if heard.load(SeqCst) {
                std::future::pending::<()>().await;
            }
        };
        tokio::select! {
            tried = self.screens.ask(tell, PATIENCE, event) => tried,
            _ = nobody => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_small_jpeg_is_taken_for_a_picture() {
        let shot = |data: &[u8]| format!("data:image/jpeg;base64,{}", STANDARD.encode(data));
        let tried = Tried { shots: vec![shot(&[0xff, 0xd8, 1]), shot(b"<svg>"), "https://example.com/a.jpg".into(), shot(&vec![0xff; LARGEST])], ..Tried::default() };
        assert_eq!(tried.pictures(), [vec![0xff, 0xd8, 1]]);
    }
}
