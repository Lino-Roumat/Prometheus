//! Web requests, with the rules that keep private text where it belongs.

use crate::models::Place;
use crate::problem::{Problem, Result};
use futures_util::StreamExt;
use reqwest::{Client, Response, StatusCode, Url};
use serde_json::Value;
use std::time::Duration;

/// The list of every model there is takes a few megabytes.
pub const LARGEST: usize = 32 * 1024 * 1024;

/// "Local" means this PC and nothing else. Another machine on the home network counts as cloud.
pub fn place_of(url: &str) -> Place {
    let local = Url::parse(url).ok().is_some_and(|u| match u.host() {
        Some(url::Host::Domain(d)) => d == "localhost",
        Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
        Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
        None => false,
    });
    if local { Place::Local } else { Place::Cloud }
}

/// An address on the open web: not this PC, not another machine at home, not a bare number.
pub fn public(url: &str) -> bool {
    Url::parse(url).ok().is_some_and(|u| match u.host() {
        Some(url::Host::Domain(d)) => {
            let d = d.trim_end_matches('.').to_lowercase();
            d.contains('.') && ![".localhost", ".local", ".lan", ".home", ".internal", ".home.arpa"].iter().any(|end| d.ends_with(end))
        }
        _ => false,
    })
}

/// Checks an address typed by a person and gives it back in one standard form.
pub fn tidy_address(text: &str) -> Result<String> {
    let bad = || Problem::new("bad_address");
    let u = Url::parse(text.trim()).map_err(|_| bad())?;
    let plain = u.username().is_empty() && u.password().is_none() && u.query().is_none() && u.fragment().is_none();
    if !matches!(u.scheme(), "http" | "https") || !u.has_host() || !plain {
        return Err(bad());
    }
    let tidy = u.as_str().trim_end_matches('/').to_string();
    if u.scheme() == "http" && place_of(&tidy) == Place::Cloud {
        // the key and the chat would cross the network readable by anyone on the way
        return Err(Problem::new("unsafe_address"));
    }
    Ok(tidy)
}

/// `limit` is for short questions such as "are you there". Answers have none, because a local model may
/// think for a long time before its first word; the person can always press stop.
pub fn client(url: &str, limit: Option<Duration>) -> Result<Client> {
    let same_place = reqwest::redirect::Policy::custom(|next| {
        // a chat is never passed on to a different address than the one the person connected
        let same = next.previous().first().is_some_and(|first| first.origin() == next.url().origin());
        if same && next.previous().len() < 5 { next.follow() } else { next.stop() }
    });
    let mut b = Client::builder().redirect(same_place);
    b = match place_of(url) {
        // Windows spends two seconds on a closed door on this PC; an open one answers in a moment
        Place::Local => b.no_proxy().connect_timeout(Duration::from_millis(500)),
        Place::Cloud => b.connect_timeout(Duration::from_secs(15)),
    };
    if let Some(limit) = limit {
        b = b.timeout(limit);
    }
    b.build().map_err(|e| Problem::new("network").detail(e.to_string()))
}

/// A request that got no answer at all. The address is left out: it can hold private parts.
pub fn unreachable(e: reqwest::Error) -> Problem {
    let e = e.without_url();
    let mut text = e.to_string();
    let mut cause = std::error::Error::source(&e);
    while let Some(c) = cause {
        text = c.to_string();
        cause = c.source();
    }
    Problem::new("unreachable").detail(text)
}

/// Everything of a reply, or the beginning of one that is longer than `most`, and whether that was all of it.
/// A broken service could go on for ever and fill the memory of the PC.
async fn begins(r: Response, most: usize) -> reqwest::Result<(Vec<u8>, bool)> {
    let (mut out, mut parts) = (vec![], r.bytes_stream());
    while let Some(part) = parts.next().await {
        out.extend_from_slice(&part?);
        if out.len() > most {
            out.truncate(most);
            return Ok((out, false));
        }
    }
    Ok((out, true))
}

/// The words of a reply that is not an answer of a model, such as a list of models or what a search found.
pub async fn whole(r: Response) -> Result<String> {
    match begins(r, LARGEST).await.map_err(unreachable)? {
        (all, true) => Ok(String::from_utf8_lossy(&all).into_owned()),
        _ => Err(Problem::new("reply_too_big")),
    }
}

/// Turns a refusal into a problem, keeping the server's own explanation.
pub async fn refused(r: Response) -> Problem {
    let status = r.status();
    let (said, _) = begins(r, 64 * 1024).await.unwrap_or_default();
    explain(status, &String::from_utf8_lossy(&said))
}

pub fn explain(status: StatusCode, text: &str) -> Problem {
    let said = serde_json::from_str::<Value>(text).ok().and_then(|v| message_in(&v)).unwrap_or_else(|| {
        if text.trim_start().starts_with('<') { String::new() } else { text.to_string() }
    });
    let low = said.to_lowercase();
    let too_long = ["context length", "context window", "context size", "too many tokens", "maximum context", "exceeds the available context"];
    let code = match status.as_u16() {
        400 | 413 | 422 if too_long.iter().any(|w| low.contains(w)) => "too_long",
        401 | 403 => "key_refused",
        402 => "no_credit",
        404 => "model_missing",
        408 | 504 => "timed_out",
        429 => "limit_reached",
        500.. => "server_error",
        _ => "refused",
    };
    Problem::new(code).detail(said)
}

/// The human sentence inside an error reply. Servers disagree on where they put it.
pub fn message_in(v: &Value) -> Option<String> {
    let e = v.get("error").or_else(|| v.get(0).and_then(|x| x.get("error"))).unwrap_or(v);
    let direct = e.as_str().or_else(|| e.get("message").and_then(Value::as_str)).or_else(|| v.get("message").and_then(Value::as_str));
    // OpenRouter hides the useful part one level down
    let deeper = e.pointer("/metadata/raw").and_then(Value::as_str);
    match (direct, deeper) {
        (Some("Provider returned error"), Some(x)) => Some(x.to_string()),
        (d, _) => d.map(String::from),
    }
}

/// A short question with a JSON answer.
pub async fn get(url: &str, key: Option<&str>, limit: Duration) -> Result<Value> {
    let mut r = client(url, Some(limit))?.get(url);
    if let Some(k) = key {
        r = r.bearer_auth(k);
    }
    read(r.send().await).await.map_err(|p| p.hide(key))
}

pub async fn post(url: &str, key: Option<&str>, body: &Value, limit: Duration) -> Result<Value> {
    let mut r = client(url, Some(limit))?.post(url).json(body);
    if let Some(k) = key {
        r = r.bearer_auth(k);
    }
    read(r.send().await).await.map_err(|p| p.hide(key))
}

pub(crate) async fn read(r: reqwest::Result<Response>) -> Result<Value> {
    let r = r.map_err(unreachable)?;
    if !r.status().is_success() {
        return Err(refused(r).await);
    }
    let text = whole(r).await?;
    if text.trim().is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_str(&text).map_err(|_| Problem::new("not_a_model_server"))
}

/// A reply as a service would send it.
#[cfg(test)]
pub(super) async fn pretend(status: u16, body: String) -> Response {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let door = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", door.local_addr().unwrap());
    tokio::spawn(async move {
        let (mut visitor, _) = door.accept().await.unwrap();
        let _ = visitor.read(&mut [0; 4096]).await;
        let head = format!("HTTP/1.1 {status} OK\r\ncontent-length: {}\r\n\r\n", body.len());
        // whoever has heard enough hangs up
        let _ = visitor.write_all(head.as_bytes()).await;
        let _ = visitor.write_all(body.as_bytes()).await;
    });
    client(&url, None).unwrap().get(&url).send().await.unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_pc_is_local() {
        for u in ["http://localhost:1/v1", "http://127.0.0.1:11434", "http://[::1]:80"] {
            assert_eq!(place_of(u), Place::Local, "{u}");
        }
        for u in ["https://openrouter.ai/api/v1", "http://192.168.1.5:8080", "http://localhost.evil.com", "http://127.0.0.1.evil.com", "nonsense"] {
            assert_eq!(place_of(u), Place::Cloud, "{u}");
        }
    }

    #[tokio::test]
    async fn a_reply_that_never_ends_is_not_read_to_its_end() {
        let long = "x".repeat(LARGEST + 1);
        assert_eq!(whole(pretend(200, long.clone()).await).await.unwrap_err().code, "reply_too_big");
        assert_eq!(whole(pretend(200, "short".into()).await).await.unwrap(), "short");
        assert_eq!(begins(pretend(200, long.clone()).await, 100).await.unwrap(), (vec![b'x'; 100], false));
        assert_eq!(refused(pretend(500, long).await).await.code, "server_error");
    }

    #[test]
    fn home_is_not_the_web() {
        assert!(public("https://example.com/a") && public("http://sub.example.org"));
        for u in ["http://localhost", "http://a.localhost", "http://127.0.0.1", "http://[::1]", "http://8.8.8.8", "http://router", "http://nas.local/x", "nonsense"] {
            assert!(!public(u), "{u}");
        }
    }

    #[test]
    fn addresses_are_checked() {
        assert_eq!(tidy_address(" https://api.x.ai/v1/ ").unwrap(), "https://api.x.ai/v1");
        for bad in ["api.x.ai", "ftp://x.ai", "https://me:pw@x.ai", "https://x.ai/?key=1", ""] {
            assert_eq!(tidy_address(bad).unwrap_err().code, "bad_address", "{bad}");
        }
        assert_eq!(tidy_address("http://x.ai/v1").unwrap_err().code, "unsafe_address");
    }

    #[test]
    fn refusals_are_understood() {
        let s = |n| StatusCode::from_u16(n).unwrap();
        assert_eq!(explain(s(400), r#"{"error":{"message":"This model's maximum context length is 4096"}}"#).code, "too_long");
        assert_eq!(explain(s(401), "").code, "key_refused");
        assert_eq!(explain(s(502), "<html>Bad gateway</html>"), Problem::new("server_error"));
        let nested = r#"{"error":{"message":"Provider returned error","metadata":{"raw":"slow down"}}}"#;
        assert_eq!(explain(s(429), nested).detail.as_deref(), Some("slow down"));
        assert_eq!(explain(s(400), r#"{"error":"plain"}"#).detail.as_deref(), Some("plain"));
    }
}
