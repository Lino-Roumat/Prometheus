//! The games that a new one begins with, and what a model has to know to change them.

use serde_json::Value;
use std::sync::LazyLock;

pub struct Ready {
    pub kind: &'static str,
    /// For the model that chooses.
    pub about: &'static str,
    page: &'static str,
}

pub const ALL: &[Ready] = &[
    Ready { kind: "jump", about: "a hero runs and jumps through levels, seen from the side", page: include_str!("ready/jump.html") },
    Ready { kind: "explore", about: "a hero walks about freely, seen from above, talks, collects and opens doors", page: include_str!("ready/explore.html") },
    Ready { kind: "puzzle", about: "boxes are pushed to their places, step by step", page: include_str!("ready/puzzle.html") },
    Ready { kind: "space", about: "a ship shoots at waves of enemies", page: include_str!("ready/space.html") },
];
pub const LOOKS: [&str; 2] = ["cartoon", "pixel"];

/// The word that stands in quotes right behind this one in the numbers of a game.
fn set(page: &mut String, name: &str, value: &str) {
    let Some(from) = page.find(&format!("\n  {name}: '")).map(|at| at + name.len() + 6) else { return };
    let Some(long) = page[from..].find('\'') else { return };
    page.replace_range(from..from + long, value);
}

impl Ready {
    pub fn of(kind: &str) -> Option<&'static Ready> {
        ALL.iter().find(|r| r.kind == kind)
    }

    /// The page in the look and with the name that the model chose. An empty one stays as it is.
    pub fn page(&self, look: &str, title: &str) -> String {
        let mut page = self.page.to_string();
        if LOOKS.contains(&look) {
            set(&mut page, "look", look);
        }
        let title: String = title.chars().filter(|c| !matches!(c, '\'' | '"' | '\\' | '<' | '>' | '`' | '&') && !c.is_control()).take(60).collect();
        let title = title.trim();
        if !title.is_empty() {
            set(&mut page, "title", title);
            if let (Some(from), Some(to)) = (page.find("<title>"), page.find("</title>")) {
                page.replace_range(from + 7..to, title);
            }
        }
        page
    }
}

/// What kinds of pictures there are, besides backgrounds.
const KINDS: [&str; 6] = ["people", "enemies", "ground", "floors", "things", "space"];

/// How the kit is used, with the names of all pictures.
pub static GUIDE: LazyLock<String> = LazyLock::new(|| {
    let all: Value = serde_json::from_str(include_str!("../../../libraries/game/pictures/pictures.json")).expect("the pictures of the kit");
    let of = |kind: &str| {
        let names = all.as_object().expect("the pictures of the kit").iter().filter(|(_, p)| p["kind"] == kind);
        names.map(|(name, _)| name.trim_start_matches("background-")).collect::<Vec<_>>().join(", ")
    };
    let pictures: Vec<String> = KINDS.iter().map(|k| format!("- {k}: {}", of(k))).collect();
    include_str!("guide.md").trim().replace("{pictures}", &pictures.join("\n")).replace("{backgrounds}", &of("backgrounds"))
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ready_game_takes_its_look_and_name() {
        for r in ALL {
            let page = r.page("pixel", "Tom's <b>big\\ day");
            assert!(page.contains("look: 'pixel'") && page.contains("title: 'Toms bbig day'") && page.contains("<title>Toms bbig day</title>"), "{}", r.kind);
            assert_eq!(page.matches("game-kit.js").count(), 1);
            assert_eq!(r.page("", ""), r.page("oil", " "));
        }
        assert!(Ready::of("chess").is_none());
    }

    #[test]
    fn the_guide_names_every_picture_and_stays_short() {
        assert!(!GUIDE.contains("{pictures}") && !GUIDE.contains("background-") && !GUIDE.contains(": \n"));
        let all: Value = serde_json::from_str(include_str!("../../../libraries/game/pictures/pictures.json")).unwrap();
        for (name, p) in all.as_object().unwrap() {
            assert!(GUIDE.contains(name.trim_start_matches("background-")), "{name}");
            assert!(p["kind"] == "backgrounds" || KINDS.iter().any(|k| p["kind"] == *k), "{name}");
        }
        // each of its words is read again for every question in such a chat
        assert!(crate::chat::tokens(&GUIDE) < 2000, "{}", crate::chat::tokens(&GUIDE));
    }
}
