//! Files for a model: all their words, or the parts that share words with the question when they are longer
//! than the model's memory.

use super::fit::tokens;
use crate::store::StoredFile;
use std::collections::{BTreeSet, HashSet};

/// A part is about this many letters, cut at the end of a line where possible.
const PART: usize = 1200;

use std::sync::{Arc, Mutex};

type Prepared = Vec<(String, HashSet<String>)>;
type Index = std::collections::HashMap<String, Arc<Prepared>>;

/// One bounded cache per open profile. Key by the exact contents, so an edit,
/// undo, replacement or changed ZIP entry cannot reuse stale passages. No
/// project names, ranking, access decisions or lists of files are cached.
#[derive(Clone, Default)]
pub(crate) struct Cache(Arc<Mutex<(usize, Index)>>);

impl Cache {
    fn prepare(&self, pair: &(String, String)) -> Arc<Prepared> {
        const LIMIT: usize = 8 * 1024 * 1024;
        let lock = || self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(hit) = lock().1.get(&pair.1) {
            return hit.clone();
        }
        let made: Arc<Prepared> = Arc::new(parts(std::slice::from_ref(pair)).into_iter().map(|p| {
            let terms = words(&p.text);
            (p.text, terms)
        }).collect());
        let size = pair.1.len() * 2 + 128 + made.iter().map(|(_, terms)|
            128 + 48 * terms.capacity() + terms.iter().map(String::len).sum::<usize>()).sum::<usize>();
        if size <= LIMIT / 2 {
            let mut cache = lock();
            if cache.0 + size > LIMIT {
                cache.1.clear();
                cache.0 = 0;
            }
            cache.0 += size;
            cache.1.insert(pair.1.clone(), made.clone());
        }
        made
    }
}

struct Part {
    text: String,
}

pub fn file_block(name: &str, text: &str) -> String {
    format!("<file name=\"{}\">\n{}\n</file>\n\n", name.replace('"', "'"), text.trim_end())
}

/// All the words of these files. Of a zip, also what could not be read.
pub fn whole(files: &[StoredFile]) -> String {
    let one = |f: &StoredFile| {
        let missing = f.zip.as_ref().map(|z| z.missing()).filter(|m| !m.is_empty()).map(|m| format!("[About {}: {m}]\n\n", f.info.name));
        missing.into_iter().chain(f.texts().iter().map(|(name, text)| file_block(name, text))).collect::<String>()
    };
    files.iter().map(one).collect()
}

/// The names of these files, and what is in those that are zips, for a model that gets only parts of them.
pub fn named(files: &[StoredFile]) -> (String, String) {
    let names: Vec<&str> = files.iter().map(|f| f.info.name.as_str()).collect();
    let inside = files.iter().filter_map(|f| f.zip.as_ref().map(|z| format!(" In {} there are: {}. {}", f.info.name, z.names(), z.missing()).trim_end().to_string()));
    (names.join(", "), inside.collect())
}

fn words(text: &str) -> HashSet<String> {
    text.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() > 1).map(String::from).collect()
}


/// Useful literal retrieval terms. This is not a request classifier: it only
/// reduces noise in matching words against the optional project context.
pub(super) fn query_terms(text: &str) -> Vec<String> {
    let stop = ["is", "it", "to", "of", "in", "on", "as", "we", "be", "do", "if", "at", "or", "me", "my", "no", "so", "up", "us", "an", "un", "il", "la", "le", "de", "du", "et", "en", "au", "sa", "ce", "se", "ne", "je", "tu", "the", "what", "which", "who", "where", "when", "how", "for", "you", "your", "and", "are", "can", "with", "this", "that", "please", "could", "would", "from",
                "les", "des", "une", "pour", "que", "qui", "quoi", "dans", "avec", "vous", "comment", "cette", "est"];
    let mut seen = HashSet::new();
    text.to_lowercase().split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() > 1 && !stop.contains(w))
        .filter(|w| seen.insert(w.to_string()))
        .take(32).map(String::from).collect()
}

fn parts(texts: &[(String, String)]) -> Vec<Part> {
    let mut out = vec![];
    for (_, text) in texts {
        let mut part = String::new();
        for line in text.split_inclusive('\n') {
            if !part.is_empty() && part.len() + line.len() > PART {
                out.push(Part { text: std::mem::take(&mut part) });
            }
            // a file without line ends is still cut
            for c in line.chars() {
                part.push(c);
                if part.len() >= PART * 2 {
                    out.push(Part { text: std::mem::take(&mut part) });
                }
            }
        }
        if !part.trim().is_empty() {
            out.push(Part { text: part });
        }
    }
    out
}

/// The best parts that fit of each text, and whether something of it is missing.
fn pick(texts: &[(String, String)], asked: &str, room: u64, cache: &Cache, matched_only: bool) -> Vec<(String, bool)> {
    let prepared: Vec<_> = texts.iter().map(|pair| cache.prepare(pair)).collect();
    let mut ranges = Vec::new();
    let mut all = Vec::new();
    for (file, parts) in prepared.iter().enumerate() {
        let start = all.len();
        all.extend(parts.iter().map(|(text, terms)| (file, text, terms)));
        ranges.push(start..all.len());
    }
    let named: Vec<HashSet<String>> = texts.iter().map(|(n, _)| words(n)).collect();
    let mut score = vec![0f64; all.len()];
    let query: Vec<String> = if matched_only { query_terms(asked) } else { words(asked).into_iter().filter(|w| w.chars().count() > 2).collect() };
    for w in query {
        let hits = all.iter().filter(|p| p.2.contains(&w)).count();
        // a word found everywhere says little
        let worth = (1.0 + all.len() as f64 / (hits as f64 + 1.0)).ln();
        for (n, p) in all.iter().enumerate() {
            if p.2.contains(&w) {
                score[n] += worth;
            }
            if named[p.0].contains(&w) {
                score[n] += worth / 2.0;
            }
        }
    }
    let place: Vec<usize> = all.iter().enumerate().map(|(n, p)| n - ranges[p.0].start).collect();
    let mut order: Vec<usize> = (0..all.len()).collect();
    // with no better reason, the beginning of each file comes first
    order.sort_by(|a, b| score[*b].total_cmp(&score[*a]).then(place[*a].cmp(&place[*b])).then(a.cmp(b)));
    let (mut taken, mut used) = (BTreeSet::new(), 0);
    for n in order {
        if matched_only && score[n] == 0.0 { continue; }
        let cost = tokens(all[n].1) + tokens(&texts[all[n].0].0) + 20;
        if used + cost <= room {
            used += cost;
            taken.insert(n);
        }
    }
    let one = |file: usize| {
        let mut of_file = ranges[file].clone();
        let mut text = String::new();
        let mut gap = false;
        for n in of_file.clone() {
            if taken.contains(&n) {
                if gap {
                    text.push_str("[...]\n");
                }
                text.push_str(all[n].1);
            }
            gap = !taken.contains(&n);
        }
        if gap && !text.is_empty() {
            text.push_str("\n[...]");
        }
        (text, of_file.any(|n| !taken.contains(&n)))
    };
    (0..texts.len()).map(one).collect()
}

/// The best parts of the files, in their order, and how many files are not complete.
pub fn choose(files: &[StoredFile], asked: &str, room: u64) -> (String, i64) {
    cached(&Cache::default(), files, asked, room)
}

pub fn cached(cache: &Cache, files: &[StoredFile], asked: &str, room: u64) -> (String, i64) {
    selected(cache, files, asked, room, false)
}

/// Positive matches only. A model that can read more does not need unrelated filler.
pub(super) fn matched(cache: &Cache, files: &[StoredFile], asked: &str, room: u64) -> (String, i64) {
    selected(cache, files, asked, room, true)
}

fn selected(cache: &Cache, files: &[StoredFile], asked: &str, room: u64, matched_only: bool) -> (String, i64) {
    let texts: Vec<Vec<(String, String)>> = files.iter().map(StoredFile::texts).collect();
    let owners: Vec<usize> = texts.iter().enumerate().flat_map(|(n, t)| vec![n; t.len()]).collect();
    let texts: Vec<(String, String)> = texts.into_iter().flatten().collect();
    let picked = pick(&texts, asked, room, cache, matched_only);
    let partial: BTreeSet<usize> = owners.iter().zip(&picked).filter(|(_, (_, part))| *part).map(|(n, _)| *n).collect();
    let blocks = texts.iter().zip(&picked).filter(|(_, (t, _))| !t.is_empty()).map(|((name, _), (t, _))| file_block(name, t));
    (blocks.collect(), partial.len() as i64)
}

/// The parts of one long text that are closest to a question, and whether something was left out.
pub fn closest(text: &str, asked: &str, room: u64) -> (String, bool) {
    if tokens(text) <= room {
        return (text.into(), false);
    }
    pick(&[(String::new(), text.into())], asked, room, &Cache::default(), false).remove(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::FileInfo;
    use serde_json::json;

    fn file(name: &str, text: &str) -> StoredFile {
        let info = FileInfo { id: name.into(), name: name.into(), kind: "text".into(), size: 0, ..FileInfo::default() };
        StoredFile { info, mime: "text/plain".into(), text: Some(text.into()), data: None, zip: None }
    }

    fn zip(name: &str, files: &[(&str, &str)]) -> StoredFile {
        let files: Vec<_> = files.iter().map(|(n, t)| json!({ "name": n, "text": t })).collect();
        StoredFile { text: None, zip: serde_json::from_value(json!({ "files": files, "left": ["logo.png"] })).unwrap(), ..file(name, "") }
    }

    #[test]
    fn unchanged_passages_are_shared_but_replacements_are_fresh() {
        let cache = Cache::default();
        let mut pair = ("same.txt".into(), "Cedar tree".into());
        let first = cache.prepare(&pair);
        assert!(Arc::ptr_eq(&first, &cache.prepare(&pair)));
        pair.1 = "Maple tree".into();
        let next = cache.prepare(&pair);
        assert!(next[0].1.contains("maple") && !next[0].1.contains("cedar"));
    }

    fn long(word: &str) -> String {
        (0..200).map(|n| format!("line {n} of filler text that says nothing useful\n{}", if n == 150 { format!("the {word} is here\n") } else { String::new() })).collect()
    }

    #[test]
    fn the_part_with_the_asked_words_is_chosen() {
        let files = [file("a.md", &long("lighthouse")), file("b.md", &long("harbour"))];
        let (text, partial) = choose(&files, "Which harbour?", 900);
        assert!(text.contains("the harbour is here") && text.contains("[...]"));
        assert!(!text.contains("lighthouse"));
        assert_eq!(partial, 2);
        assert!(tokens(&text) < 1000);
    }


    #[test]
    fn optional_project_context_never_fills_with_unrelated_passages() {
        let files = [file("one.md", &long("lighthouse")), file("two.md", &long("harbour"))];
        let (text, partial) = matched(&Cache::default(), &files, "Where is the lighthouse?", 1200);
        assert!(text.contains("the lighthouse is here") && !text.contains("the harbour is here"), "{text}");
        assert_eq!(partial, 2);
        let (empty, partial) = matched(&Cache::default(), &files, "What is this?", 1200);
        assert!(empty.is_empty());
        assert_eq!(partial, 2);
        let (short, _) = matched(&Cache::default(), &[file("ui.md", "The UI is blue.")], "UI", 100);
        assert!(short.contains("The UI is blue."));
    }

    #[test]
    fn without_a_match_each_file_gives_its_beginning() {
        let (text, _) = choose(&[file("a.md", &long("x")), file("b.md", &long("y"))], "???", 900);
        assert_eq!(text.matches("line 0 of").count(), 2);
    }

    #[test]
    fn a_zip_gives_the_files_in_it_that_matter_and_counts_as_one() {
        let sea = zip("sea.zip", &[("src/tide.rs", &long("moon")), ("src/boat.rs", &long("mast")), ("notes.md", &long("keel"))]);
        let (text, partial) = choose(std::slice::from_ref(&sea), "where is the mast?", 900);
        assert!(text.contains("<file name=\"sea.zip/src/boat.rs\">") && text.contains("the mast is here"), "{text}");
        assert_eq!(partial, 1);
        let (names, inside) = named(&[sea, file("a.md", "a")]);
        assert_eq!(names, "sea.zip, a.md");
        assert_eq!(inside, " In sea.zip there are: src/tide.rs, src/boat.rs, notes.md. Prometheus can't read these files in it: logo.png.");
    }

    #[test]
    fn text_without_line_ends_is_cut_too() {
        assert!(parts(&[("a".into(), "é".repeat(10_000))]).len() > 5);
    }
}
