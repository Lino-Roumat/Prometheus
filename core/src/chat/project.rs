//! What a project adds to a question: its instructions and its files. When the files are longer than the
//! model's memory, the parts closest to the question are chosen, and the person is told.

use super::fit::{self, tokens, PICTURE};
use super::parts;
use crate::models::Model;
use crate::problem::Result;
use crate::store::{FilesLeft, Project, Store, StoredFile};
use crate::wire::{Picture, Turn};
use base64::{engine::general_purpose::STANDARD, Engine};

/// The files of a project, as far as a model can use them.
#[derive(Default)]
pub struct Files {
    cache: parts::Cache,
    texts: Vec<StoredFile>,
    /// All the words in them.
    whole: String,
    pictures: Vec<Picture>,
    /// Pictures it can't see.
    unseen: i64,
}

impl Files {
    pub fn read(store: &Store, p: &Project, model: &Model) -> Result<Files> {
        let mut out = Files { cache: store.passages.clone(), ..Files::default() };
        for f in &p.files {
            let mut file = store.file(&f.id)?;
            match file.data.take() {
                None => out.texts.push(file),
                Some(data) if model.vision => out.pictures.push(Picture { mime: file.mime, base64: STANDARD.encode(data) }),
                _ => out.unseen += 1,
            }
        }
        out.whole = parts::whole(&out.texts);
        Ok(out)
    }

    /// The words of each of them.
    pub fn words(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.texts.iter().filter_map(|f| f.text.as_deref())
    }

    /// The room they take. They never get more than half, so that the conversation keeps some too.
    pub fn cost(&self, room: u64) -> u64 {
        let words = if self.whole.is_empty() { 0 } else { tokens(&self.whole) };
        (words + PICTURE * self.pictures.len() as u64).min(room / 2)
    }
}

/// `asked` is the words of the question, without what is attached to it.
pub fn add(turns: &mut [Turn], p: &Project, files: Files, memory: Option<u64>, asked: &str) -> FilesLeft {
    let system = &mut turns[0].text;
    system.push_str(&format!("\n\nThis chat is part of the person's project \"{}\".", p.name));
    if !p.about.is_empty() {
        system.push_str(&format!(" It is about: {}", p.about));
    }
    if !p.instructions.is_empty() {
        system.push_str(&format!("\n\nTheir instructions for every chat in it:\n{}", p.instructions));
    }
    let Files { cache, texts, whole, mut pictures, unseen } = files;
    let mut left = FilesLeft { pictures: unseen, ..FilesLeft::default() };
    let last = turns.len() - 1;
    let mut room = memory.map(|m| {
        let all = fit::room(m);
        (all / 2).min(all.saturating_sub(fit::cost(&turns[0]) + fit::cost(&turns[last])))
    });
    if let Some(r) = &mut room {
        let fitting = pictures.len().min((*r / 2 / PICTURE) as usize);
        left.pictures += (pictures.len() - fitting) as i64;
        pictures.truncate(fitting);
        *r -= PICTURE * fitting as u64;
    }
    if whole.is_empty() || room.is_none_or(|r| tokens(&whole) <= r) {
        // always the same words at the start, so a local model does not read them again each time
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
    turns[last].pictures.extend(pictures);
    left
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
        let start = Instant::now();
        let texts: Vec<_> = p.files.iter().map(|f| store.file(&f.id).unwrap()).collect();
        let read = start.elapsed().as_micros();
        let start = Instant::now();
        let whole = parts::whole(&texts);
        let converted = start.elapsed().as_micros();
        let start = Instant::now();
        let mut turns = [Turn::new("system", ""), Turn::new("user", "How many notes?")];
        add(&mut turns, &p, Files { texts, whole, ..Files::default() }, Some(8192), "How many notes?");
        let assembled = start.elapsed().as_micros();
        let bytes = turns[0].text.len();
        assert_eq!(turns[0].text.matches("<file name=").count(), count);
        println!("files={count} bytes={bytes} queue_us={queued} read_us={read} conversion_us={converted} assembly_us={assembled}");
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
