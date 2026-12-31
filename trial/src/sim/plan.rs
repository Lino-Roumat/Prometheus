//! What a pretend model writes for a plan, see core/src/plan. Of a wish, it takes what stands after "Points:", with a new
//! line for each "|". The checks are in the page itself, in a remark that begins with "checks", and what it says when
//! it looks at them once more in one that begins with "again".

use serde_json::Value;

/// None when it isn't asked for a plan.
pub fn said(b: &Value) -> Option<String> {
    let all = b["messages"].as_array()?;
    let words = |m: &Value| m["content"].as_str().unwrap_or("").to_string();
    let system = words(all.first()?);
    if system.starts_with("Somebody asks for a game or an app.") || system.starts_with("Somebody wants a change to their game or app.") {
        let wish = words(&all[1]);
        let points = wish.split_once("Points:").map_or("", |(_, p)| p.lines().next().unwrap_or(""));
        return Some(points.split('|').map(|p| format!("- {}\n", p.trim())).collect());
    }
    if !system.starts_with("You test a page that somebody else wrote") {
        return None;
    }
    let page = words(&all[1]);
    let remark = |name: &str| page.split_once(&format!("/*{name}\n")).and_then(|(_, r)| r.split_once("*/")).map_or(String::new(), |(r, _)| r.into());
    Some(if all.len() > 2 { remark("again") } else { format!("```js\n{}\n```", remark("checks")) })
}
