//! Skills from a link. Prometheus asks GitHub without the person's key, so it only sees what everybody can see, and
//! GitHub learns nothing but which repository was asked for. What comes is kept as it was at one commit, so what the
//! person read is what they get.

use super::bundle::{from_zip, Opened};
use crate::github::is_name;
use crate::problem::{Problem, Result};
use crate::store::Origin;
use crate::wire::http;
use futures_util::StreamExt;
use regex::Regex;
use reqwest::Response;
use std::sync::LazyLock;
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(120);
/// The largest repository that is looked through, as a zip.
const LARGEST: usize = 80 << 20;
const AGENT: &str = "Prometheus";

/// What a link means.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Link {
    pub repo: String,
    /// The branch and the folder, which only the repository can tell apart. Empty for all of it.
    pub place: String,
    /// The skill, when it is named.
    pub name: String,
}

/// Reads what people copy: the address of a page on GitHub or skills.sh, or the line that installs a skill.
pub fn read_link(text: &str) -> Option<Link> {
    let words: Vec<&str> = text.split_whitespace().map(|w| w.trim_matches(['"', '\'', '`', ',', '(', ')', '<', '>'])).collect();
    let name = words.iter().position(|w| *w == "--skill" || *w == "-s").and_then(|n| words.get(n + 1)).map_or("", |w| w);
    let short = |w: &&&str| !w.starts_with(['-', '/', '.', '~', '@']) && w.contains('/') && !w.contains("://");
    let one = words.iter().find(|w| w.contains("://")).or_else(|| words.iter().find(short))?;
    let bare = one.trim_start_matches("git+").trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.");
    let bare = bare.split(['?', '#']).next().unwrap_or("").trim_matches('/');
    let mut parts: Vec<&str> = bare.split('/').collect();
    let host = match parts[0].to_lowercase().as_str() {
        "github.com" => 'g',
        "raw.githubusercontent.com" => 'r',
        "skills.sh" => 's',
        // another place on the web
        _ if one.contains("://") => return None,
        _ => '-',
    };
    if host != '-' {
        parts.remove(0);
    }
    let owner = parts.first()?;
    let (repo, at) = parts.get(1)?.split_once('@').unwrap_or((parts[1], ""));
    let repo = format!("{owner}/{}", repo.trim_end_matches(".git"));
    let rest = &parts[2..];
    let mut link = Link { repo, name: if name.is_empty() { at.into() } else { name.into() }, ..Link::default() };
    match host {
        'g' if rest.first().is_some_and(|k| ["tree", "blob", "raw"].contains(k)) => link.place = rest[1..].join("/"),
        'g' if !rest.is_empty() => return None,
        'r' => link.place = rest.join("/"),
        's' if !rest.is_empty() => link.name = rest[rest.len() - 1].into(),
        '-' if !rest.is_empty() => link.place = format!("HEAD/{}", rest.join("/")),
        _ => {}
    }
    Some(link).filter(|l| is_name(&l.repo))
}

fn silent(e: reqwest::Error) -> Problem {
    http::unreachable(e).app("GitHub")
}

/// Everything of a reply, as long as it isn't too much.
async fn all_of(r: Response) -> Result<Vec<u8>> {
    let mut out = vec![];
    let mut parts = r.bytes_stream();
    while let Some(part) = parts.next().await {
        out.extend_from_slice(&part.map_err(silent)?);
        if out.len() > LARGEST {
            return Err(Problem::new("skill_too_big"));
        }
    }
    Ok(out)
}

async fn get(url: &str, web: &str) -> Result<Vec<u8>> {
    let mut to = url.to_string();
    // GitHub sends the person on to the place where it keeps its files
    for _ in 0..4 {
        let r = http::client(&to, Some(LIMIT))?.get(&to).header("user-agent", AGENT).send().await.map_err(silent)?;
        let s = r.status();
        if s.is_success() {
            return all_of(r).await;
        }
        if !s.is_redirection() {
            return Err(match s.as_u16() {
                // for one that is private or was never there it asks for a password
                401 | 403 | 404 | 410 => Problem::new("skill_repo_missing"),
                429 => Problem::new("github_busy"),
                _ => Problem::new("github_trouble"),
            });
        }
        let next = r.headers().get("location").and_then(|l| l.to_str().ok()).unwrap_or("").to_string();
        // plain http only between a test and itself
        if !next.starts_with("https://") && http::place_of(&next) != http::place_of(web) {
            return Err(Problem::new("github_trouble"));
        }
        to = next;
    }
    Err(Problem::new("github_trouble"))
}

/// The branches and tags of a repository, each with its commit, as git lists them. "HEAD" is the usual one.
fn read_refs(data: &[u8]) -> Vec<(String, String)> {
    static LINE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9a-f]{4}([0-9a-f]{40}) ([^\n\x00]+)").unwrap());
    let text = String::from_utf8_lossy(data);
    LINE.captures_iter(&text).map(|c| (c[2].trim_start_matches("refs/heads/").trim_start_matches("refs/tags/").to_string(), c[1].to_string())).collect()
}

/// The commit, the branch that was named, and the folder in it.
fn choose(refs: &[(String, String)], place: &str) -> Option<(String, String, String)> {
    let place = place.trim_start_matches("refs/heads/").trim_start_matches("refs/tags/").trim_matches('/');
    let commit = |name: &str| refs.iter().find(|(n, _)| n == name).map(|(_, c)| c.clone());
    if place.is_empty() {
        return Some((commit("HEAD").or_else(|| refs.first().map(|r| r.1.clone()))?, String::new(), String::new()));
    }
    // a branch can have "/" in its name, so the longest that fits is meant
    let named = refs.iter().map(|(n, _)| n).filter(|n| place == n.as_str() || place.starts_with(&format!("{n}/"))).max_by_key(|n| n.len());
    if let Some(name) = named {
        let branch = if name == "HEAD" { String::new() } else { name.clone() };
        return Some((commit(name)?, branch, place[name.len()..].trim_matches('/').into()));
    }
    let (first, rest) = place.split_once('/').unwrap_or((place, ""));
    let is_commit = first.len() == 40 && first.chars().all(|c| c.is_ascii_hexdigit());
    is_commit.then(|| (first.to_lowercase(), first.to_lowercase(), rest.into()))
}

/// The folder of a skill, when the link leads to a file in it.
fn folder(path: &str) -> &str {
    let is_file = path.rsplit('/').next().is_some_and(|f| f.contains('.') && !f.starts_with('.'));
    if is_file { path.rsplit_once('/').map_or("", |(p, _)| p) } else { path }
}

pub struct Fetched {
    pub all: Vec<Opened>,
    pub repo: String,
    pub version: String,
    pub branch: String,
    /// What the link leads to.
    pub path: String,
    pub name: String,
}

impl Fetched {
    pub fn origin(&self, path: &str) -> Origin {
        Origin::Github { repo: self.repo.clone(), path: path.into(), version: self.version.clone(), branch: self.branch.clone() }
    }
}

pub async fn fetch(web: &str, link: &Link) -> Result<Fetched> {
    let refs = read_refs(&get(&format!("{web}/{}.git/info/refs?service=git-upload-pack", link.repo), web).await?);
    let (version, branch, path) = choose(&refs, &link.place).ok_or_else(|| Problem::new("skill_repo_missing"))?;
    let zip = get(&format!("{web}/{}/archive/{version}.zip", link.repo), web).await?;
    let all = tokio::task::spawn_blocking(move || from_zip(&zip, true)).await.map_err(|e| Problem::new("files").detail(e.to_string()))??;
    Ok(Fetched { all, repo: link.repo.clone(), version, branch, path: folder(&path).into(), name: link.name.clone() })
}

/// The commit a branch is at now, without getting any files.
pub async fn newest(web: &str, repo: &str, branch: &str) -> Result<String> {
    let refs = read_refs(&get(&format!("{web}/{repo}.git/info/refs?service=git-upload-pack"), web).await?);
    choose(&refs, branch).map(|(c, _, _)| c).ok_or_else(|| Problem::new("skill_repo_missing"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_read_however_they_were_copied() {
        let l = |repo: &str, place: &str, name: &str| Some(Link { repo: repo.into(), place: place.into(), name: name.into() });
        for (text, is) in [
            ("https://github.com/a/b", l("a/b", "", "")),
            (" https://www.github.com/a/b.git ", l("a/b", "", "")),
            ("https://github.com/a/b/tree/main/skills/x?tab=readme#top", l("a/b", "main/skills/x", "")),
            ("https://github.com/a/b/blob/feat/one/x/SKILL.md", l("a/b", "feat/one/x/SKILL.md", "")),
            ("https://raw.githubusercontent.com/a/b/refs/heads/main/x/SKILL.md", l("a/b", "refs/heads/main/x/SKILL.md", "")),
            ("https://skills.sh/a/b/grill-me", l("a/b", "", "grill-me")),
            ("npx skills add a/b --skill \"x\"", l("a/b", "", "x")),
            ("npx skills add https://github.com/a/b -s x", l("a/b", "", "x")),
            ("a/b@x", l("a/b", "", "x")),
            ("a/b", l("a/b", "", "")),
            ("a/b/skills/x", l("a/b", "HEAD/skills/x", "")),
            ("https://github.com/a/b/issues/3", None),
            ("https://example.com/a/b", None),
            ("grill-me", None),
            ("", None),
            ("https://github.com/a", None),
            ("../a/b", None),
        ] {
            assert_eq!(read_link(text), is, "{text}");
        }
    }

    #[test]
    fn a_branch_with_a_slash_is_told_from_a_folder() {
        let (a, b, c) = ("a".repeat(40), "b".repeat(40), "c".repeat(40));
        let data = format!("001e# service=git-upload-pack\n0000015{} HEAD\0multi_ack symref=HEAD:refs/heads/main\n003d{} refs/heads/main\n0044{} refs/heads/feat/one\n003e{} refs/tags/v1\n0000", format!("5{a}"), a, b, c);
        let refs = read_refs(data.as_bytes());
        assert_eq!(refs.len(), 4, "{refs:?}");
        let is = |place: &str| choose(&refs, place);
        assert_eq!(is(""), Some((a.clone(), String::new(), String::new())));
        assert_eq!(is("HEAD/x/y"), Some((a.clone(), String::new(), "x/y".into())));
        assert_eq!(is("feat/one/x"), Some((b.clone(), "feat/one".into(), "x".into())));
        assert_eq!(is("refs/heads/main/x"), Some((a.clone(), "main".into(), "x".into())));
        assert_eq!(is("v1"), Some((c, "v1".into(), String::new())));
        assert_eq!(is(&format!("{b}/x")), Some((b.clone(), b, "x".into())));
        assert_eq!(is("gone/x"), None);
        assert_eq!((folder("a/SKILL.md"), folder("a/b"), folder("SKILL.md"), folder("a/.hidden")), ("a", "a/b", "", "a/.hidden"));
    }
}
