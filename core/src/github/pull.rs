//! Sending what changed in a project as a pull request, or adding it to the one the folder is on.

use super::bring::parts;
use super::bundle::{branch_name, Bundle, OURS};
use super::folder::Folder;
use super::{work, GitHub};
use crate::problem::{Problem, Result};
use crate::store::{Project, Pull, Repo};
use serde_json::{json, Value};
use std::path::PathBuf;
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;

/// A pull request that only needs the person's yes.
pub struct Ready {
    pub repo: Repo,
    pub bundle: Bundle,
    /// The one it is added to.
    pub adds: Option<Pull>,
    branch: Option<String>,
    folder: PathBuf,
    remote: Option<git2::Oid>,
    pub recovered: Option<Sent>,
    prior: Option<Value>,
}

/// What came of it.
pub struct Sent {
    pub pull: Pull,
    pub url: String,
    pub commit: String,
}

pub fn of(p: &Value) -> Option<Pull> {
    Some(Pull { number: p["number"].as_u64()?, branch: p["head"]["ref"].as_str()?.into(), title: p["title"].as_str().unwrap_or("").into() })
}

// Shared across chats working on the same project. Never store authorization.
pub(super) fn pending(project: &str, repo: &Repo) -> String {
    format!("{}push/{}/{}", crate::store::PRIVATE, project, repo.name.to_ascii_lowercase())
}

impl GitHub {
    /// The newest pull request made from a branch, and whether it is "open", "merged" or "closed".
    pub async fn pull_of(&self, repo: &Repo, branch: Option<&str>) -> Result<Option<(Pull, &'static str)>> {
        let Some(branch) = branch.filter(|b| *b != repo.main) else { return Ok(None) };
        let owner = repo.name.split('/').next().unwrap_or("");
        let head: String = url::form_urlencoded::byte_serialize(format!("{owner}:{branch}").as_bytes()).collect();
        let all = self.api.list(&format!("/repos/{}/pulls?head={head}&state=all", repo.name), None, 10).await?;
        let state = |p: &Value| if p["state"] == "open" { "open" } else if p["merged_at"].is_string() { "merged" } else { "closed" };
        let best = all.iter().find(|p| p["state"] == "open").or(all.first());
        Ok(best.and_then(|p| Some((of(p)?, state(p)))))
    }

    /// Works out what would be sent, and where. Changes nothing on GitHub.
    pub async fn prepare(&self, project: &Project) -> Result<Ready> {
        let (repo, folder) = parts(project)?;
        let repo = Repo { pull: repo.pull, ..self.about(&repo.name).await? };
        if repo.archived {
            return Err(Problem::new("github_archived").detail(repo.name));
        }
        let (data, at) = (self.data.clone(), folder.clone());
        let branch = work(move || Ok(Folder::open(&at, &data)?.branch())).await?;
        let adds = match self.pull_of(&repo, branch.as_deref()).await? {
            Some((p, "open")) => Some(p),
            Some((p, how)) => return Err(Problem::new(if how == "merged" { "github_merged" } else { "github_closed" }).detail(p.number.to_string())),
            None => None,
        };
        let to = adds.as_ref().map(|p| p.branch.clone());
        let (data, at, name, main, door) = (self.data.clone(), folder.clone(), repo.name.clone(), repo.main.clone(), self.door(CancellationToken::new()).await?);
        let key = pending(&project.id, &repo);
        let prior = self.store.setting(&key)?;
        let mut guard = prior.clone();
        let original = branch.clone();
        let bundle = work(move || {
            let f = Folder::open(&at, &data)?;
            // what is new there decides what has to be sent
            f.fetch(&name, &door, |_| {})?;
            let mut arrived = None;
            let mut resume = None;
            if let Some(record) = prior {
                let changed = || Problem::new("github_pending").detail(record["branch"].as_str().unwrap_or(""));
                let target = record["branch"].as_str().ok_or_else(changed)?;
                let tip = record["tip"].as_str().ok_or_else(changed)?;
                let current = f.there(target).map(|id| id.to_string());
                if current.as_deref() == Some(tip) {
                    // A push survived. A different checkout must never silently start a second PR.
                    if original.as_deref() != Some(target) || f.mine(target) != f.there(target) {
                        // A lost push reply left the folder on the source branch.
                        // Only the recorded destination and exact reviewed tree qualify.
                        if !target.starts_with(OURS) || !record["number"].is_null() || to.is_some()
                            || f.mine(target).is_some() || record["source"] != json!(original) {
                            return Err(changed());
                        }
                        resume = Some(target.to_owned());
                    }
                    arrived = Some((tip.to_owned(), record["number"].as_u64()));
                } else {
                    // A missing branch may have been renamed or deleted after
                    // a successful push. Only a person may dismiss this attempt.
                    return Err(changed());
                }
            }
            let bundle = f.bundle(&main, to.as_deref())?;
            if f.branch() != original || to.as_ref().is_some_and(|target| Some(target) != original.as_ref()) {
                return Err(Problem::new("github_changed"));
            }
            // Begun before and not finished. Any other branch gets nothing without a pull request the person
            // knows, and the name of one that is only here is no reason to use it.
            let again = f.branch().filter(|b| b.starts_with(OURS) && f.there(b).is_some());
            if let Some(target) = &resume {
                if !f.same_tree(&bundle, target)? { return Err(Problem::new("github_pending").detail(target)); }
            }
            let target = to.or(resume).or(again);
            if target.is_none() && !bundle.files.is_empty() {
                if let Some(other) = f.matching_remote(&bundle, &main)? {
                    return Err(Problem::new("github_same_tree").detail(other));
                }
            }
            let remote = target.as_deref().and_then(|b| f.there(b));
            Ok((bundle, target, remote, arrived))
        });
        let (bundle, branch, remote, arrived) = bundle.await?;
        let mut recovered = None;
        if let Some((tip, expected)) = arrived {
            if let Some(p) = &adds {
                let unsure = || Problem::new("github_unconfirmed").detail(&p.branch);
                if expected.is_some_and(|n| n != p.number) { return Err(unsure()); }
                let actual = self.api.get(&format!("/repos/{}/pulls/{}", repo.name, p.number)).await?;
                let sent = receipt(&actual, &repo.name, &p.branch, p.number, &tip).ok_or_else(unsure)?;
                self.keep(&project.id, &Repo { pull: Some(sent.pull.clone()), ..repo.clone() })?;
                if bundle.files.is_empty() { recovered = Some(sent); }
                if !self.store.clear_if_same(&key, guard.as_ref().ok_or_else(unsure)?)? { return Err(unsure()); }
                guard = None;
            } else if expected.is_some() {
                return Err(Problem::new("github_pending").detail(branch.as_deref().unwrap_or("")));
            }
        }
        if let Some(f) = bundle.files.iter().find(|f| f.path.contains(".github/workflows/")) {
            return Err(Problem::new("github_workflow").detail(&f.path));
        }
        Ok(Ready { repo, bundle, adds, branch, folder, remote, recovered, prior: guard })
    }

    /// Sends it. Runs to its end once begun: half a pull request is worse than one more.
    pub fn send(&self, project: &str, r: Ready, title: &str, about: &str, runtime: &Handle) -> Result<Sent> {
        let door = runtime.block_on(self.door(CancellationToken::new()))?;
        let f = Folder::open(&r.folder, &self.data)?;
        let current = self.store.project(project)?;
        if current.folder.as_deref().map(std::path::Path::new) != Some(r.folder.as_path())
            || current.repo.as_ref().map(|repo| &repo.name) != Some(&r.repo.name) {
            return Err(Problem::new("github_changed"));
        }
        let branch = r.branch.unwrap_or_else(|| branch_name(title, |n| f.has_branch(n)));
        f.fetch(&r.repo.name, &door, |_| {})?;
        if f.there(&branch) != r.remote { return Err(Problem::new("github_changed")); }
        // Approval can remain on screen while another client opens or closes a PR.
        // Never reuse it for a different destination.
        let now = runtime.block_on(self.pull_of(&r.repo, Some(&branch)))?;
        match (now, &r.adds) {
            (None, None) => (),
            (Some((p, "open")), Some(was)) if p.number == was.number && p.branch == branch => (),
            _ => return Err(Problem::new("github_changed")),
        }
        let message = if about.is_empty() { title.to_string() } else { format!("{title}\n\n{about}") };
        let key = pending(project, &r.repo);
        if self.store.setting(&key)? != r.prior { return Err(Problem::new("github_changed")); }
        let attempt = crate::store::new_id();
        let mut previous = r.prior;
        let mut remember = |id: git2::Oid, pushed: bool, number: Option<u64>| {
            let record = json!({
                "branch": branch, "tip": id.to_string(), "number": number, "attempt":attempt, "source":f.branch(),
                "before": r.remote.map(|id| id.to_string()), "pushed": pushed
            });
            if !self.store.claim_setting(&key, previous.as_ref(), &record)? { return Err(Problem::new("github_changed")); }
            previous = Some(record);
            Ok(())
        };
        let adding = r.adds.as_ref().map(|p| p.number);
        let sent = f.send(&r.bundle, &r.repo, &branch, &message, &self.person()?, &door, |id| remember(id, false, adding))?;
        remember(sent, true, adding)?;
        let tip = sent.to_string();
        let base = format!("/repos/{}/pulls", r.repo.name);
        let unsure = || Problem::new("github_unconfirmed").detail(&branch);
        let number = match r.adds {
            Some(p) => p.number,
            None => {
                let body = json!({ "title": title, "body": about, "head": branch, "base": r.repo.main });
                // A lost response can mean the PR already exists. Read once, never repeat the POST.
                let made = runtime.block_on(self.api.post(&base, &body));
                match made.as_ref().ok().and_then(|p| p["number"].as_u64()).filter(|n| *n > 0) {
                    Some(n) => n,
                    None => match runtime.block_on(self.pull_of(&r.repo, Some(&branch))) {
                        Ok(Some((p, "open"))) => p.number,
                        Ok(None) if made.is_err() => return Err(Problem::new("github_half").detail(&branch)),
                        _ => return Err(unsure()),
                    },
                }
            }
        };
        // Preserve the PR identity even if the final read fails or its branch moves.
        remember(sent, true, Some(number))?;
        // This is also the receipt for an addition to an existing PR. Never invent its URL.
        let p = runtime.block_on(self.api.get(&format!("{base}/{number}"))).map_err(|_| unsure())?;
        let sent = receipt(&p, &r.repo.name, &branch, number, &tip).ok_or_else(unsure)?;
        self.keep(project, &Repo { pull: Some(sent.pull.clone()), ..r.repo }).map_err(|_| unsure())?;
        if !self.store.clear_if_same(&key, previous.as_ref().ok_or_else(unsure)?)? { return Err(unsure()); }
        Ok(sent)
    }
}

/// A branch push by itself says nothing about which PR contains those files.
fn receipt(p: &Value, repo: &str, branch: &str, number: u64, tip: &str) -> Option<Sent> {
    let pull = of(p)?;
    let url = p["html_url"].as_str()?;
    if number == 0 || pull.number != number || p["state"] != "open" || pull.branch != branch
        || p["head"]["sha"] != tip || !p["head"]["repo"]["full_name"].as_str()?.eq_ignore_ascii_case(repo)
        || !url.eq_ignore_ascii_case(&format!("https://github.com/{repo}/pull/{number}"))
    {
        return None;
    }
    Some(Sent { pull, url: url.into(), commit: tip.into() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_matching_open_pull_request_confirms_a_push() {
        let p = json!({"number": 7, "head": {"ref": "work", "sha": "abc", "repo": {"full_name":"lino/boat"}}, "state": "open", "html_url": "https://github.com/lino/boat/pull/7"});
        let confirmed = |p: &Value| receipt(p, "lino/boat", "work", 7, "abc").is_some();
        assert!(confirmed(&p));
        for (field, wrong) in [
            ("/html_url", Value::Null), ("/html_url", json!("")), ("/html_url", json!("https://github.com/lino/boat/pull/71")),
            ("/html_url", json!("https://example.org/lino/boat/pull/7")), ("/state", json!("closed")), ("/number", json!(5)),
            ("/head/sha", json!("def")), ("/head/ref", json!("other")), ("/head/repo/full_name", json!("other/boat")),
        ] {
            let mut changed = p.clone();
            *changed.pointer_mut(field).unwrap() = wrong;
            assert!(!confirmed(&changed), "{field}");
        }
    }
}
