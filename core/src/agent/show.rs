//! The tool with which a model gives the person a button that opens what it made. Nothing starts before
//! they press it, see `apps`.

use super::look::{spec, word};
use super::pages::Check;
use super::run::means;
use super::session::Session;
use crate::tools::{At, Deed, Outcome, Tool, ToolSpec};
use async_trait::async_trait;
use regex::Regex;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::{Arc, LazyLock};

pub const SHOW: &str = "show_app";

/// The port and the rest of an address on this PC. Other addresses are never opened.
pub fn here(page: &str) -> Option<(u16, String)> {
    let rest = page.strip_prefix("http://")?;
    let (host, way) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let (name, port) = host.split_once(':')?;
    let fine = ["localhost", "127.0.0.1", "0.0.0.0", "[::1]"].contains(&name);
    let port = port.parse().ok().filter(|p| fine && *p > 0)?;
    Some((port, if way.is_empty() { "/".into() } else { way.into() }))
}

pub fn is_page(path: &str) -> bool {
    Path::new(path).extension().is_some_and(|e| e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm"))
}

/// Whether a page counts on something that is not in the project, such as a library from the internet.
fn loads_from_outside(page: &str) -> bool {
    static OUTSIDE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?ix) \bsrc \s* = \s* ["']? (?:https?:)?// | <link \b [^>]* \bhref \s* = \s* ["']? (?:https?:)?// | ["'`] https?://[^"'`\s]+ \. (?:m?js|css|json) ["'`] | \b(?:fetch|import|url) \s* \( \s* ["'`]? https?:// | \bfrom \s+ ["'] https?://"#).unwrap()
    });
    OUTSIDE.is_match(page)
}

pub struct ShowApp(pub Arc<Session>);

impl ShowApp {
    fn check(&self, i: &Value) -> Result<Value, String> {
        let (command, page) = (word(i, "command"), word(i, "page"));
        let folder = self.0.folder.find(word(i, "folder")).map(|p| (p.inside && p.path.is_dir()).then_some(p.name))?;
        let folder = folder.ok_or("That is not a folder of the project.")?;
        let name = Some(word(i, "name")).filter(|n| !n.is_empty()).map(String::from);
        let name = name.unwrap_or_else(|| self.0.folder.root.file_name().unwrap_or_default().to_string_lossy().into());
        let mut app = json!({ "name": name, "folder": folder });
        let server = page.contains("://");
        if server {
            here(page).ok_or("The page must be a file of the project or on this PC, such as http://localhost:3000.")?;
        } else if !page.is_empty() {
            let file = self.0.folder.find(page)?;
            if !file.inside || !is_page(page) || !file.path.is_file() {
                return Err(format!("{page} is not a page of the project."));
            }
            if !command.is_empty() {
                return Err("Give the command and the address it listens on as page, such as http://localhost:3000. For a page that needs no server, leave the command out.".into());
            }
            let words = std::fs::read_to_string(&file.path).unwrap_or_default();
            app["internet"] = json!(i["internet"] == true || i["internet"] == "true" || loads_from_outside(&words));
            app["page"] = json!(file.name);
            return Ok(app);
        }
        if command.is_empty() {
            return Err("Give the command that starts it, or its page.".into());
        }
        if self.0.runner.is_none() {
            return Err("Programs can't be run yet. The person can turn this on, on the project's page.".into());
        }
        let means = means(command);
        if means.deletes {
            return Err("Leave out of the command what deletes files.".into());
        }
        app["command"] = json!(command);
        app["internet"] = json!(means.internet || i["internet"] == true || i["internet"] == "true");
        if server {
            app["page"] = json!(page);
        } else {
            app["typed"] = json!(i["console"] == true || i["console"] == "true");
        }
        Ok(app)
    }
}

#[async_trait]
impl Tool for ShowApp {
    fn deed(&self) -> Deed {
        Deed::Looked
    }
    fn spec(&self) -> ToolSpec {
        let inputs = json!({
            "name": { "type": "string", "description": "What it is called" },
            "command": { "type": "string", "description": "What starts it, such as python game.py. None for a page that needs no server." },
            "page": { "type": "string", "description": "Its file, such as index.html, or the address of its server" },
            "console": { "type": "boolean", "description": "True when the person types in a text window" },
            "internet": { "type": "boolean", "description": "True when the app needs the internet" },
        });
        let about = "Gives the person a Play button that opens the app, game or page you made. Use it once at the end, when you checked that it works. It starts nothing now.";
        spec(SHOW, about, inputs, &["name"])
    }
    fn starting(&self, i: &Value) -> Value {
        json!({ "name": word(i, "name") })
    }
    async fn run(&self, i: Value, _: &At<'_>) -> Outcome {
        let mut app = match self.check(&i) {
            Ok(app) => app,
            Err(e) => return Outcome::failed(e, self.starting(&i)),
        };
        if let Some(page) = app["page"].as_str().filter(|_| app["command"].is_null()) {
            let mut now = self.starting(&i);
            let mut result = self.0.check_for_play(page).await;
            if matches!(result, Some(Check::Due | Check::Skipped)) {
                match self.0.try_page(page, None).await {
                    Err(e) => return Outcome::failed(e, now),
                    Ok((said, shown, Check::Failed, picture)) => {
                        now["trouble"] = shown["trouble"].clone();
                        return Outcome::failed(format!("There is no Play button yet. {said}"), now).with_picture(picture);
                    }
                    Ok((_, _, check, _)) => result = Some(check),
                }
            }
            if result == Some(Check::Failed) || self.0.page_failed(page) {
                now["trouble"] = json!(true);
                return Outcome::failed("There is no Play button yet. The page failed its last check. Repair it and run try_page again.", now);
            }
            if matches!(result, Some(Check::Offline | Check::Unopened)) {
                app["incomplete"] = json!(true);
                return Outcome::done("The person can open a manual preview with Play. The check was incomplete. Say that it is unverified.", app);
            }
        }
        Outcome::done(format!("The person now has a Play button for {}, which opens it in a window of its own. Tell them to press it, and not how to start it by hand.", app["name"]), app)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_addresses_on_this_pc_are_opened() {
        assert_eq!(here("http://localhost:3000"), Some((3000, "/".into())));
        assert_eq!(here("http://127.0.0.1:8080/app/?a=1"), Some((8080, "/app/?a=1".into())));
        for no in ["https://localhost:3000", "http://localhost", "http://localhost:0", "http://localhost.evil.com:80", "http://example.com:80/", "http://localhost:3000@evil.com/", "file:///c:/x.html", "http://evil@localhost:3000"] {
            assert_eq!(here(no), None, "{no}");
        }
    }

    #[test]
    fn a_page_that_needs_the_internet_is_recognised() {
        for yes in ["<script src=\"https://cdn.example.com/three.min.js\">", "<link rel=stylesheet href='//fonts.example.com/a.css'>", "import * as THREE from 'https://unpkg.com/three'", "fetch(`https://api.example.com/tides`)"] {
            assert!(loads_from_outside(yes), "{yes}");
        }
        for no in ["<script src=\"game.js\">", "<a href=\"https://example.com\">more</a>", "<svg xmlns=\"http://www.w3.org/2000/svg\">", "fetch('/api/tides')"] {
            assert!(!loads_from_outside(no), "{no}");
        }
    }
}
