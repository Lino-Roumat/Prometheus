//! Inspect an interrupted submission without checking out files, pushing, or
//! opening a PR. The durable record describes an attempt, never an approval.
use super::bring::parts;
use super::folder::{broken, Folder};
use super::pull::{of, pending};
use super::{work, GitHub};
use crate::problem::{Problem, Result};
use crate::store::Project;
use git2::{Oid, StatusOptions};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

fn changed() -> Problem { Problem::new("github_changed") }

impl Folder {
    fn evidence(&self, branch: &str, tip: Oid, main: &str) -> Result<Value> {
        let current = self.there(branch);
        let state = match current {
            None => "missing",
            Some(head) if head == tip => "exact",
            Some(head) if self.holds(head, tip) => "advanced",
            Some(_) => "different",
        };
        // Include other names that still contain the original commit. A
        // matching tree or similar name alone is not proof of a push.
        let mut found = Vec::new();
        if current.is_none_or(|head| !self.holds(head, tip)) {
            for item in self.git.references_glob("refs/remotes/origin/*").map_err(broken)? {
                let item = item.map_err(broken)?;
                let Some(id) = item.target() else { continue };
                let Some(name) = item.name().map_err(broken)?.strip_prefix("refs/remotes/origin/") else { continue };
                if self.holds(id, tip) {
                    found.push(name.to_owned());
                    if found.len() == 20 { break; }
                }
            }
        }
        let mut options = StatusOptions::new();
        options.include_untracked(true).recurse_untracked_dirs(true).exclude_submodules(true).update_index(false);
        let status = self.git.statuses(Some(&mut options)).map_err(broken)?;
        let paths: Vec<_> = status.iter().filter_map(|s| s.path().ok().map(String::from))
            .filter(|p| !crate::agent::is_secret(p)).take(50).collect();
        let here = self.here(main)?;
        Ok(json!({
            "state":state, "head":current.map(|id| id.to_string()), "other":found,
            "local":here, "paths":paths, "checkout":self.git.refname_to_id("HEAD").ok().map(|id| id.to_string())
        }))
    }
}

impl GitHub {
    pub(super) async fn inspect_push(&self, project: &Project) -> Result<Value> {
        let (repo, folder) = parts(project)?;
        let record = self.store.setting(&pending(&project.id, &repo))?.ok_or_else(changed)?;
        let branch = record["branch"].as_str().ok_or_else(changed)?.to_owned();
        let tip = Oid::from_str(record["tip"].as_str().ok_or_else(changed)?).map_err(broken)?;
        let now = self.about(&repo.name).await?;
        if !now.name.eq_ignore_ascii_case(&repo.name) { return Err(changed()); }
        let (data, name, target) = (self.data.clone(), now.name.clone(), branch.clone());
        let door = self.door(CancellationToken::new()).await?;
        let mut report = work(move || {
            let f = Folder::open(&folder, &data)?;
            f.fetch(&name, &door, |_| {})?;
            f.evidence(&target, tip, &now.main)
        }).await?;
        report["attempt"] = record.clone();
        report["repo"] = json!(repo.name);
        let number = match record["number"].as_u64() {
            Some(n) => Some(n),
            None => self.pull_of(&repo, Some(&branch)).await?.map(|(p, _)| p.number),
        };
        if let Some(n) = number {
            let p = match self.api.get(&format!("/repos/{}/pulls/{n}", repo.name)).await {
                Ok(p) => p,
                Err(e) if e.code == "github_missing" => return Ok(report),
                Err(e) => return Err(e),
            };
            let url = format!("https://github.com/{}/pull/{n}", repo.name);
            if n > 0 && of(&p).is_some_and(|pr| pr.number == n)
                && p["html_url"].as_str().is_some_and(|u| u.eq_ignore_ascii_case(&url))
                && p["head"]["repo"]["full_name"].as_str().is_some_and(|r| r.eq_ignore_ascii_case(&repo.name))
            {
                let state = if p["merged_at"].is_string() || p["merged"] == true { "merged" }
                    else if p["state"] == "closed" { "closed" }
                    else if p["state"] == "open" { "open" } else { "unknown" };
                let head = &p["head"];
                let contains = head["sha"] == record["tip"] || (head["ref"] == branch
                    && head["sha"] == report["head"] && report["state"] == "advanced");
                report["pull"] = json!({"number":n, "url":url, "state":state, "branch":head["ref"],
                    "head":head["sha"], "contains":contains});
            }
        }
        Ok(report)
    }

    // A follow-up commit is safe to acknowledge only with an open PR
    // whose independently fetched head includes the recorded commit.
    pub(super) async fn advanced_push(&self, project: &Project) -> Result<Option<Value>> {
        let (repo, _) = parts(project)?;
        if self.store.setting(&pending(&project.id, &repo))?.is_none() { return Ok(None); }
        let report = self.inspect_push(project).await?;
        let p = &report["pull"];
        if report["state"] != "advanced" || p["state"] != "open" || p["contains"] != true
            || p["branch"] != report["attempt"]["branch"] || p["head"] != report["head"]
            || report["local"]["branch"] != p["branch"] {
            return Ok(None);
        }
        self.finish_push(project, &report)?;
        Ok(Some(report))
    }

    pub(super) fn finish_push(&self, project: &Project, report: &Value) -> Result<()> {
        let (repo, _) = parts(project)?;
        let current = self.store.project(&project.id)?;
        if current.folder != project.folder || current.repo.as_ref().map(|r| &r.name) != Some(&repo.name)
            || !self.store.clear_if_same(&pending(&project.id, &repo), &report["attempt"])? {
            return Err(changed());
        }
        Ok(())
    }
}
