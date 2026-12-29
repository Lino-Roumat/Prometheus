//! What models online can do that their services don't tell: how far they can think, known by their names. Read in the
//! guides of OpenAI (developers.openai.com/api/docs/guides/reasoning) and xAI (docs.x.ai, "Reasoning") in December 2026.

use super::efforts;

/// The name without who made it, as in "openai/gpt-oss-120b".
fn bare(id: &str) -> String {
    id.to_lowercase().rsplit('/').next().unwrap_or_default().to_string()
}

/// "gpt-6.1-sol" is (6, 1) and "sol".
fn gpt(name: &str) -> Option<((u32, u32), &str)> {
    let (version, kind) = name.strip_prefix("gpt-").map(|r| r.split_once('-').unwrap_or((r, "")))?;
    let (major, minor) = version.split_once('.').unwrap_or((version, "0"));
    Some(((major.parse().ok()?, minor.parse().ok()?), kind))
}

/// OpenAI's first models that think: o1, o3 and o4.
fn o_series(name: &str) -> bool {
    let mut l = name.chars();
    l.next() == Some('o') && l.next().is_some_and(|n| n.is_ascii_digit())
}

/// The models of OpenAI that think. They take tools and a level together only in its newer way of asking.
pub fn thinks_at_openai(id: &str) -> bool {
    let name = bare(id);
    o_series(&name) || gpt(&name).is_some_and(|((major, _), kind)| major >= 5 && !chats_only(kind))
}

fn chats_only(kind: &str) -> bool {
    kind.starts_with("chat") || kind.starts_with("search")
}

/// Empty when there is nothing to choose, or nothing is known. A level a service refuses all the same is left out when
/// it says so, see `wire/openai.rs`.
pub fn levels(id: &str) -> Vec<String> {
    let name = bare(id);
    let three = ["low", "medium", "high"];
    if name.starts_with("gpt-oss") || (o_series(&name) && !name.ends_with("deep-research")) {
        return efforts(&three);
    }
    if let Some((version, kind)) = gpt(&name) {
        let has = |k: &str| kind.split('-').any(|part| part == k);
        if version < (5, 0) || chats_only(kind) || (has("pro") && version < (5, 2)) {
            return vec![];
        }
        if has("pro") {
            return efforts(&["medium", "high", "xhigh"]);
        }
        let off = match version {
            (5, minor) => minor >= 1 && !has("codex"),
            // the larger ones always think
            (6, 0) => has("sol") || has("luna"),
            (6, 1) => has("terra"),
            _ => false,
        };
        let mut out = efforts(if off { &["off"] } else { &[] });
        out.extend(efforts(&three));
        out.extend(efforts(if version >= (5, 2) { &["xhigh"] } else { &[] }));
        return out;
    }
    let Some(version) = name.strip_prefix("grok-").and_then(|r| r.split('-').next()) else { return vec![] };
    match version {
        "4.3" => efforts(&["off", "low", "medium"]),
        "4.5" => efforts(&three),
        "4.6" | "4.7" => efforts(&["low", "medium", "high", "xhigh"]),
        // the older ones think as they like
        "2" | "3" | "4" | "4.1" | "4.20" | "code" | "build" => vec![],
        v if v.starts_with(|c: char| c.is_ascii_digit()) && !name.contains("non-reasoning") => efforts(&three),
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_model_offers_what_its_maker_says() {
        for (id, offers) in [
            ("gpt-4o", ""),
            ("gpt-5", "low medium high"),
            ("gpt-5-mini-2025-08-07", "low medium high"),
            ("gpt-5-chat-latest", ""),
            ("gpt-5-pro", ""),
            ("gpt-5.1", "off low medium high"),
            ("gpt-5.3-codex", "low medium high xhigh"),
            ("gpt-5.4-mini", "off low medium high xhigh"),
            ("gpt-5.4-pro-2026-03-05", "medium high xhigh"),
            ("gpt-5.6", "off low medium high xhigh"),
            ("gpt-6-sol", "off low medium high xhigh"),
            ("gpt-6-astra", "low medium high xhigh"),
            ("gpt-6.1-sol", "low medium high xhigh"),
            ("gpt-6.1-terra", "off low medium high xhigh"),
            ("gpt-6.3-astra", "low medium high xhigh"),
            ("o3", "low medium high"),
            ("o4-mini-2025-04-16", "low medium high"),
            ("openai/gpt-oss-120b", "low medium high"),
            ("grok-4", ""),
            ("grok-4.20-0309-reasoning", ""),
            ("grok-4.3", "off low medium"),
            ("grok-4.5-latest", "low medium high"),
            ("grok-4.7", "low medium high xhigh"),
            ("grok-5", "low medium high"),
            ("olmo-3", ""),
            ("Qwen/Qwen4-32B", ""),
        ] {
            assert_eq!(levels(id).join(" "), offers, "{id}");
        }
        assert!(["gpt-5.4", "gpt-5-pro", "o3", "gpt-6.2-sol"].iter().all(|m| thinks_at_openai(m)));
        assert!(!["gpt-4.1", "gpt-5-chat-latest", "chatgpt-4o-latest", "gpt-oss-20b"].iter().any(|m| thinks_at_openai(m)));
    }
}
