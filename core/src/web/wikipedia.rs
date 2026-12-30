//! One credential-free search after exhaustion. No page fetches or arbitrary destinations.
use super::{Hit, RESULTS};
use crate::problem::{Problem, Result};
use crate::wire::http;
use serde_json::Value;
use std::time::Duration;

const API: &str = "https://en.wikipedia.org/w/api.php";

pub(super) async fn after(
    primary: Result<Vec<Hit>>, recent: Option<&str>, service: &str,
    enabled: impl FnOnce() -> Result<bool>,
    backup: impl std::future::Future<Output = Result<Vec<Hit>>>,
) -> Result<Vec<Hit>> {
    let found = match primary {
        Err(p) if p.code == "web_used_up" && recent.is_none() && enabled()? =>
            backup.await.map_err(|p| p.app("Wikipedia"))?,
        other => other.map_err(|p| p.app(service))?,
    };
    Ok(super::filtered(found))
}

fn trouble() -> Problem {
    Problem::new("web_trouble")
}

pub(super) async fn search(words: &str) -> Result<Vec<Hit>> {
    let reply = http::client(API, Some(Duration::from_secs(15)))?
        .get(API)
        .header("User-Agent", "PrometheusDesktop/1.0 (https://github.com/Lino-Roumat/prometheus)")
        .query(&[
            ("action", "query"), ("format", "json"), ("formatversion", "2"),
            ("generator", "search"), ("gsrsearch", words), ("gsrlimit", &RESULTS.to_string()),
            ("prop", "extracts"), ("exintro", "1"), ("explaintext", "1"),
            ("exlimit", "max"), ("exchars", "1200"),
        ])
        .send().await.map_err(|_| trouble())?;
    if !reply.status().is_success() {
        return Err(trouble());
    }
    parse(&http::whole(reply).await.map_err(|_| trouble())?)
}

fn parse(body: &str) -> Result<Vec<Hit>> {
    let data: Value = serde_json::from_str(body).map_err(|_| trouble())?;
    let mut pages = match data["query"]["pages"].as_array() {
        Some(pages) => pages.iter().collect::<Vec<_>>(),
        None if data.get("batchcomplete").is_some() && data.get("error").is_none() => return Ok(vec![]),
        _ => return Err(trouble()),
    };
    pages.sort_by_key(|p| p["index"].as_u64().unwrap_or(u64::MAX));
    Ok(pages.into_iter().filter_map(|p| {
        let id = p["pageid"].as_u64()?;
        let passage = p["extract"].as_str()?.trim();
        if passage.is_empty() { return None; }
        Some(Hit {
            title: p["title"].as_str()?.into(),
            url: format!("https://en.wikipedia.org/?curid={id}"),
            passages: vec![passage.chars().take(1200).collect()],
            date: None,
        })
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn only_exhaustion_with_permission_uses_the_second_service() {
        for (code, allowed, recent, expected) in [
            ("web_used_up", true, None, true), ("web_used_up", false, None, false),
            ("web_used_up", true, Some("day"), false), ("web_too_fast", true, None, false),
            ("web_trouble", true, None, false),
        ] {
            let mut called = false;
            let response = after(Err(Problem::new(code)), recent, "primary", || Ok(allowed), async {
                called = true;
                parse(r#"{"query":{"pages":[{"pageid":17,"title":"Sky","extract":"Blue"}]}}"#)
            }).await;
            assert_eq!(called, expected);
            assert_eq!(response.is_ok_and(|v| v.len() == 1), expected);
        }
        assert!(after(Err(Problem::new("web_used_up")), None, "primary", || Ok(true), async { Err(trouble()) }).await.is_err());
    }

    #[test]
    fn only_usable_articles_with_public_addresses_survive() {
        let body = r#"{"query":{"pages":[{"pageid":17,"title":"Sky","extract":"Blue","url":"file:///bad"},{"pageid":17,"title":"Sky","extract":"Blue"},{"pageid":5,"title":"Empty","extract":""}]}}"#;
        let hits = super::super::filtered(parse(body).unwrap());
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].url, "https://en.wikipedia.org/?curid=17");
        assert_eq!(hits[0].passages, ["Blue"]);
        assert!(parse(r#"{"error":{"info":"secret"}}"#).is_err());
        assert!(parse("broken").is_err());
    }
}
