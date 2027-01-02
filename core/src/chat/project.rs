//! Project context. Local models that can read project files get a small selection of relevant
//! passages rather than every document. A model without the reading tool still gets the original
//! full/budgeted context, so it is never left with only references it cannot open.

use super::fit::{self, tokens, PICTURE};
use super::parts;
use crate::models::{Model, Place};
use crate::problem::Result;
use crate::store::{FileInfo, FilesLeft, Project, Store, StoredFile};
use crate::tools::Tools;
use crate::wire::{Picture, Turn};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::collections::HashSet;

/// Retain all of a tiny corpus for ambiguous questions and efficient prefix reuse.
/// Otherwise read only ranked candidates, and place a stricter ceiling on automatic
/// text than on an intentional read_project_file call.
const TINY_BYTES: u64 = 640;
const TINY_FILES: usize = 4;
const CANDIDATES: usize = 8;
const PASSAGES: u64 = 768;
const MANIFEST: usize = 1000;

#[derive(Default)]
pub struct Files {
    cache: parts::Cache,
    texts: Vec<StoredFile>,
    whole: String,
    /// Image metadata only until it is known that the picture fits.
    pictures: Vec<FileInfo>,
    unseen: i64,
    /// Names of all available documents, even if none was relevant.
    manifest: String,
    compact: bool,
    omitted: i64,
}

impl Files {
    pub fn read(store: &Store, p: &Project, model: &Model, tools: &Tools, _memory: Option<u64>, asked: &str) -> Result<Files> {
        let can_read = tools.iter().flat_map(|t| t.available_names()).any(|name| name == "read_project_file");
        let text_files: Vec<_> = p.files.iter().filter(|f| f.kind != "image").collect();
        let tiny = text_files.len() <= TINY_FILES && text_files.iter()
            .map(|f| f.size.max(0) as u64).fold(0u64, u64::saturating_add) <= TINY_BYTES;
        let compact = model.place == Place::Local && can_read && !tiny;
        Self::from_project(store, p, model.vision, compact, asked)
    }

    fn from_project(store: &Store, p: &Project, vision: bool, compact: bool, asked: &str) -> Result<Files> {
        let mut out = Files { cache: store.passages.clone(), compact, ..Files::default() };
        let text_files: Vec<_> = p.files.iter().filter(|f| f.kind != "image").collect();
        let picked: HashSet<String> = if compact {
            let terms = parts::query_terms(asked);
            let query = terms.iter().map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(" OR ");
            // The UI's search catalog omits linked files. If there is room after
            // ranked content matches, include matching live names as a fallback too.
            let mut ids = store.project_file_matches(&p.id, &query, CANDIDATES)?;
            let named: Vec<_> = text_files.iter().filter(|f| {
                let name = parts::query_terms(&f.name);
                terms.iter().any(|w| name.contains(w))
            }).map(|f| f.id.clone()).collect();
            for id in named {
                if ids.len() >= CANDIDATES { break; }
                if !ids.contains(&id) { ids.push(id); }
            }
            ids.truncate(CANDIDATES);
            ids.into_iter().collect()
        } else {
            text_files.iter().map(|f| f.id.clone()).collect()
        };
        out.manifest = if compact {
            let names = text_files.iter().map(|f| f.name.as_str()).collect::<Vec<_>>().join(", ");
            fit::cut(&names, MANIFEST)
        } else { String::new() };
        for f in &p.files {
            if f.kind == "image" {
                if vision { out.pictures.push(f.clone()); } else { out.unseen += 1; }
            } else if picked.contains(&f.id) {
                out.texts.push(store.file(&f.id)?);
            } else {
                out.omitted += 1;
            }
        }
        if !compact { out.whole = parts::whole(&out.texts); }
        Ok(out)
    }

    /// The words of the selected project files, for optional resource hints.
    pub fn words(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.texts.iter().filter_map(|f| f.text.as_deref())
    }

    /// Reserve room for this selection before fitting chat attachments.
    pub fn cost(&self, room: u64) -> u64 {
        let words = if self.compact {
            // Optional passages must not take room away from the person's
            // explicit attachments. The final budget accounts for those first.
            tokens(&self.manifest) + 60
        } else if self.whole.is_empty() { 0 } else { tokens(&self.whole) };
        (words + PICTURE * self.pictures.len() as u64).min(room / 2)
    }
}

/// `asked` is the words of the question, without what is attached to it.
pub fn add(store: &Store, turns: &mut [Turn], p: &Project, files: Files, memory: Option<u64>, asked: &str) -> Result<FilesLeft> {
    let system = &mut turns[0].text;
    system.push_str(&format!("\n\nThis chat is part of the person's project \"{}\".", p.name));
    if !p.about.is_empty() {
        system.push_str(&format!(" It is about: {}", p.about));
    }
    if !p.instructions.is_empty() {
        system.push_str(&format!("\n\nTheir instructions for every chat in it:\n{}", p.instructions));
    }
    let Files { cache, texts, whole, mut pictures, unseen, manifest, compact, omitted } = files;
    let mut left = FilesLeft { pictures: unseen, ..FilesLeft::default() };
    let last = turns.len() - 1;
    let mut room = memory.map(|m| {
        let all = fit::room(m);
        (all / 2).min(all.saturating_sub(fit::cost(&turns[0]) + fit::cost(&turns[last])))
    });
    if let Some(r) = &mut room {
        let fitting = pictures.len().min((*r / 2 / PICTURE) as usize);
        left.pictures += (pictures.len() - fitting) as i64;
        // Put a picture named in the question before generic pictures, but do
        // not otherwise change the original selection or its order.
        if compact && fitting < pictures.len() && fitting > 0 {
            let terms = parts::query_terms(asked);
            pictures.sort_by_cached_key(|f| std::cmp::Reverse(parts::query_terms(&f.name).iter().filter(|w| terms.contains(w)).count()));
        }
        pictures.truncate(fitting);
        *r -= PICTURE * fitting as u64;
    }
    if compact {
        let (_, inside) = parts::named(&texts);
        let budget = room.unwrap_or(PASSAGES + tokens(&manifest))
            .saturating_sub(tokens(&manifest) + 60).min(PASSAGES);
        let inside = fit::cut(&inside, 400);
        let (chosen, partial) = parts::matched(&cache, &texts, asked, budget.saturating_sub(tokens(&inside)));
        left.partial = omitted + partial;
        // Always disclose this selective read. The model can open any named
        // file with the ordinary project tool, even if it did not match.
        turns[0].text.push_str(&format!("\n\nThe project's files are {manifest}. Only a small selection comes with the question. Use read_project_file for other files or fuller context when needed; never assume the excerpts cover everything."));
        turns[last].text.insert_str(0, &chosen);
        if !inside.is_empty() { turns[last].text.insert_str(0, &format!("[{}]\n\n", inside.trim())); }
    } else if whole.is_empty() || room.is_none_or(|r| tokens(&whole) <= r) {
        if !whole.is_empty() {
            turns[0].text.push_str(&format!("\n\nThe project's files:\n\n{}", whole.trim_end()));
        }
    } else {
        let (names, inside) = parts::named(&texts);
        let (chosen, partial) = parts::cached(&cache, &texts, asked, room.unwrap_or(0).saturating_sub(tokens(&inside)));
        left.partial = partial;
        turns[0].text.push_str(&format!("\n\nThe project's files are {names}. They are too long to read at once, so only parts of them come with the question. Say so when the answer may be in a part you were not given.{inside}"));
        turns[last].text.insert_str(0, &chosen);
    }
    for f in pictures {
        let file = store.file(&f.id)?;
        if let Some(data) = file.data {
            turns[last].pictures.push(Picture { mime: file.mime, base64: STANDARD.encode(data) });
        } else {
            left.pictures += 1;
        }
    }
    Ok(left)
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{NewFile, ProjectChange};

    fn new_project(store: &Store, name: &str) -> Project {
        store.new_project(&ProjectChange { name: Some(name.into()), ..ProjectChange::default() }).unwrap()
    }

    fn import(store: &Store, project: &mut Project, name: &str, body: &str) -> String {
        let f = store.add_file(NewFile { name: name.into(), mime: "text/plain".into(), size: body.len() as i64, text: Some(body.into()), data: None, zip: None, follows: false }).unwrap();
        *project = store.add_project_file(&project.id, &f.id).unwrap();
        f.id
    }

    #[test]
    fn only_a_bounded_selection_of_live_project_files_is_read() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("cost.db")).unwrap();
        let mut p = new_project(&store, "Sea");
        let mut other = new_project(&store, "Other");
        let hidden = import(&store, &mut other, "remote.md", "Lighthouse location is secret-other-project.");
        for n in 0..50 {
            import(&store, &mut p, &format!("note-{n}.md"), &format!("An unrelated note {n}. {}", "A sentence of filler. ".repeat(120)));
        }
        let mine = import(&store, &mut p, "keeper.md", &format!("{}The lighthouse keeper is Maren.\n{}", "A sentence of filler.\n".repeat(80), "A different sentence.\n".repeat(80)));
        let q = "Who keeps the lighthouse?";
        let files = Files::from_project(&store, &p, false, true, q).unwrap();
        assert_eq!(files.texts.len(), 1);
        assert_eq!(files.texts[0].info.id, mine);
        assert_eq!(files.omitted, 50);
        let mut turns = [Turn::new("system", ""), Turn::new("user", q)];
        let left = add(&store, &mut turns, &p, files, Some(8192), q).unwrap();
        assert!(turns[0].text.contains("keeper.md") && turns[0].text.contains("read_project_file"));
        assert!(turns[1].text.contains("keeper is Maren") && !turns[1].text.contains("secret-other-project"));
        assert!(left.partial >= 50);
        assert!(tokens(&turns[1].text) < PASSAGES + 40);
        assert!(!store.project_file_matches(&p.id, "\"lighthouse\"", 8).unwrap().contains(&hidden));
        // Removing the matching file leaves no stale result from another project.
        p = store.remove_project_file(&p.id, &mine).unwrap();
        let files = Files::from_project(&store, &p, false, true, q).unwrap();
        assert!(files.texts.is_empty());
    }

    #[test]
    fn vision_does_not_read_unfitting_image_data_and_nonvision_keeps_count() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("cost.db")).unwrap();
        let mut p = new_project(&store, "Map");
        let f = store.add_file(NewFile { name: "map.png".into(), mime: "image/png".into(), size: 3, text: None, data: Some("AAAA".into()), zip: None, follows: false }).unwrap();
        p = store.add_project_file(&p.id, &f.id).unwrap();
        let files = Files::from_project(&store, &p, true, true, "map").unwrap();
        assert_eq!(files.pictures, [f]);
        let mut turns = [Turn::new("system", ""), Turn::new("user", "map")];
        let left = add(&store, &mut turns, &p, files, Some(1024), "map").unwrap();
        assert_eq!(left.pictures, 1);
        assert!(turns[1].pictures.is_empty());
        let files = Files::from_project(&store, &p, true, false, "map").unwrap();
        let left = add(&store, &mut turns, &p, files, Some(8192), "map").unwrap();
        assert_eq!(left.pictures, 0);
        assert_eq!(turns[1].pictures[0].base64, "AAAA");
        assert_eq!(Files::from_project(&store, &p, false, false, "map").unwrap().unseen, 1);
    }
}

/// Synthetic inputs only. Run with --show-output for timings. Set PROMETHEUS_BENCH_MODEL
/// to an installed local Ollama model to include provider-reported prefill, never inferred
/// from end-to-end latency. The normal suite runs entirely offline.
#[tokio::test]
async fn project_file_costs() {
    use crate::chat::gate::Gate;
    use crate::store::{NewFile, ProjectChange};
    use std::time::Instant;

    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("cost.db")).unwrap();
    let gate = Gate::default();
    let model = std::env::var("PROMETHEUS_BENCH_MODEL").ok().filter(|s| !s.is_empty());
    for count in [0, 5, 50] {
        let mut p = store.new_project(&ProjectChange { name: Some(format!("Test {count}")), ..ProjectChange::default() }).unwrap();
        for n in 0..count {
            let text = format!("Note {n}. {}", "A short synthetic line. ".repeat(5));
            let f = store.add_file(NewFile { name: format!("{n}.txt"), mime: "text/plain".into(), size: text.len() as i64, text: Some(text), data: None, zip: None, follows: false }).unwrap();
            p = store.add_project_file(&p.id, &f.id).unwrap();
        }
        let start = Instant::now();
        let _turn = gate.enter("local", "same", 1, None, || {}).await;
        let queued = start.elapsed().as_micros();
        let baseline = Files::from_project(&store, &p, false, false, "How many notes?").unwrap();
        let mut before = [Turn::new("system", ""), Turn::new("user", "How many notes?")];
        add(&store, &mut before, &p, baseline, Some(8192), "How many notes?").unwrap();
        let baseline_bytes: usize = before.iter().map(|t| t.text.len()).sum();
        let start = Instant::now();
        let files = Files::from_project(&store, &p, false, count > TINY_FILES, "How many notes?").unwrap();
        let read = start.elapsed().as_micros();
        let document_count = files.texts.len();
        let start = Instant::now();
        let mut turns = [Turn::new("system", ""), Turn::new("user", "How many notes?")];
        add(&store, &mut turns, &p, files, Some(8192), "How many notes?").unwrap();
        let assembled = start.elapsed().as_micros();
        let bytes: usize = turns.iter().map(|t| t.text.len()).sum();
        if count > TINY_FILES {
            assert!(bytes < 2000 && bytes < baseline_bytes, "{bytes} vs {baseline_bytes}");
            assert!(document_count <= CANDIDATES);
        } else {
            assert_eq!(turns[0].text.matches("<file name=").count(), count);
        }
        println!("files={count} candidate_files={document_count} baseline_bytes={baseline_bytes} bytes={bytes} queue_us={queued} read_us={read} assembly_us={assembled}");
        if let Some(name) = &model {
            use serde_json::{json, Value};
            let messages: Vec<_> = turns.iter().map(|t| json!({"role":t.role, "content":t.text})).collect();
            let client = reqwest::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).build().unwrap();
            let result: Value = client.post("http://127.0.0.1:11434/api/chat")
                .json(&json!({"model":name, "messages":messages, "stream":false, "options":{"num_ctx":8192,"num_predict":1}}))
                .send().await.unwrap().error_for_status().unwrap().json().await.unwrap();
            println!("files={count} prefill_ns={}", result["prompt_eval_duration"].as_u64().unwrap());
        }
    }
}
