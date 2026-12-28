//! Putting a ready game into the project's folder, see core/src/games.

use super::change::save;
use super::place::Place;
use super::session::{exists, Session};
use super::show::is_page;
use super::text::Text;
use crate::tools::{At, Outcome};
use serde_json::Value;
use std::sync::Arc;

impl Session {
    /// A new page, and a file of ours beside it that it needs. What is there already stays.
    pub async fn start_page(self: &Arc<Self>, page: &str, words: String, beside: &'static str, ours: String, shown: &Value, at: &At<'_>) -> Outcome {
        let there = |place: &Place| Err(format!("{} is there already. Change it with edit_file, or give another name in file, such as game.html.", place.name));
        let found = self.folder.find(page).and_then(|p| if !p.inside || !is_page(&p.name) { Err(format!("{page} is not a page in the project. Give a name such as index.html.")) } else if exists(&p.path) { there(&p) } else { Ok(p) });
        let place = match found {
            Ok(p) => p,
            Err(e) => return Outcome::failed(e, shown.clone()),
        };
        self.change(shown, at, move |_, state| {
            let kit = place.path.with_file_name(beside);
            if !exists(&kit) {
                // it is long and never read, so it isn't compared line by line
                Text::new(&ours).write(&kit, beside)?;
                state.made.insert(place.name.rsplit_once('/').map_or(beside.into(), |(folder, _)| format!("{folder}/{beside}")));
            }
            save(&place, None, words, state, true)
        })
        .await
    }
}
