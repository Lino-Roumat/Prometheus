//! The kit that games are made with (`libraries/kit`), as a file of the project, and the ready pictures and
//! sounds for games without the kit (`libraries/sprites`, `libraries/sounds`). A page of a project may only use what lies beside it, and a model can't write
//! files of this size. So when it writes a page that counts on one of them, that one comes along by itself. The kit
//! holds Phaser too, so the game runs anywhere, also without Prometheus and without internet.

use super::place::{Folder, Place};
use crate::skills::{pictures, sounds};
use regex::Regex;
use std::sync::{Arc, LazyLock};

/// The files, what each is put together from, and what it is.
const FILES: [(&str, &[&str], &str); 11] = [
    ("game-kit.js", &["phaser", "game-kit"], "the kit and Phaser 4"),
    ("ready-sprites.js", &["ready-sprites"], "the ready pictures"),
    ("ready-sounds.js", &["ready-sounds"], "the ready sounds"),
    ("game-map.js", &["game-map"], "rooms and paths"),
    ("game-turns.js", &["game-turns"], "turn order and actions"),
    ("game-fight.js", &["game-fight"], "health and effects"),
    ("game-deck.js", &["game-deck"], "cards and piles"),
    ("game-items.js", &["game-items"], "inventory and shops"),
    ("game-story.js", &["game-story"], "talk and quests"),
    ("game-save.js", &["game-save"], "runs and lasting progress"),
    ("touch-keys.js", &["touch-keys"], "the buttons for a touch screen"),
];
/// Finds a file of the interface, where the libraries are.
pub type ScreenFile = Arc<dyn Fn(&str) -> Option<Vec<u8>> + Send + Sync>;

/// What was put there, in words for the model.
pub fn is(file: &str) -> &'static str {
    FILES.iter().find(|f| file.rsplit('/').next().is_some_and(|n| n.eq_ignore_ascii_case(f.0))).map_or("", |f| f.2)
}

/// Its guide goes on top, for whoever goes on with the game in another program.
static GUIDE: LazyLock<String> = LazyLock::new(|| {
    let skill = include_str!("../../skills/make-a-game/SKILL.md").replace("\r\n", "\n");
    let guide = skill.split_once("\n# The kit\n").map_or("", |(_, g)| g).trim().replace("*/", "* /");
    format!("/*!\nThe game kit of Prometheus, with Phaser 4 inside. Don't change this file. How to use it:\n\n{guide}\n\n\nPhaser:\n{}*/\n", include_str!("../../skills/make-a-game/PHASER-LICENSE").replace("\r\n", "\n"))
});

fn used(what: &str, guide: &str) -> String {
    format!("/*!\n{what} of Prometheus. Don't change this file. How to use it:\n\n{}\n*/\n", guide.replace("*/", "* /"))
}

const TOUCH: &str = "touchKeys('ArrowLeft', 'ArrowRight', 'Space') at the end of the page shows a button for each key on a touch screen. While one is held it does what the key does. touchKeys('ArrowLeft', 'p', { p: 'Potion' }) gives one a name.";

fn guide(name: &str) -> String {
    match name {
        "game-kit.js" => GUIDE.clone(),
        "ready-sounds.js" => used("Ready sounds and music", &sounds::GUIDE),
        "touch-keys.js" => used("Buttons on a touch screen for a game that listens to keys", TOUCH),
        "ready-sprites.js" => used("Ready pixel pictures", &pictures::GUIDE),
        _ => String::new(), // plain scripts already start with their guide
    }
}

/// Where the page expects each of them, as the page writes it.
fn wanted(page: &str) -> impl Iterator<Item = (&str, &str)> {
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<!--.*?-->|<script\b([^>]*)>.*?</script\s*>"#).unwrap());
    static SRC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)\ssrc\s*=\s*["']?(?:\./)*((?:[\w-]+/)*([\w-]+\.js))(?:[?#"'\s]|$)"#).unwrap());
    TAG.captures_iter(page).filter_map(|tag| {
        let c = SRC.captures(tag.get(1)?.as_str())?;
        let name = c.get(2)?.as_str();
        (!is(name).is_empty()).then_some((c.get(1)?.as_str(), name))
    })
}

/// Puts them beside a page that was just written, unless something lies there already. Returns their places.
pub fn beside(folder: &Folder, screen: &ScreenFile, page: &Place, words: &str) -> Result<Vec<Place>, String> {
    let mut out = vec![];
    if !page.inside || !super::show::is_page(&page.name) {
        return Ok(out);
    }
    let home = page.name.rsplit_once('/').map_or(String::new(), |(f, _)| format!("{f}/"));
    for (asked, name) in wanted(words) {
        let place = folder.find(&format!("{home}{asked}"))?;
        let Some((name, parts, _)) = FILES.iter().find(|f| f.0.eq_ignore_ascii_case(name)) else { continue };
        if !place.inside || super::session::exists(&place.path) {
            continue;
        }
        let Some(parts) = parts.iter().map(|p| screen(&format!("libraries/{p}.js"))).collect::<Option<Vec<_>>>() else {
            return Err(format!("{asked} is missing here, so the game can't run in this project."));
        };
        let all = [guide(name).into_bytes(), parts.join(&b"\n"[..])].concat();
        let written = place.path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(&place.path, all));
        written.map_err(|e| super::text::why(&place.name, &e))?;
        out.push(place);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_page_that_asks_for_it_gets_it() {
        let one = |page| wanted(page).map(|w| w.0).collect::<Vec<_>>();
        assert_eq!(one("<title>x</title>\n<script src=\"game-kit.js\"></script>"), ["game-kit.js"]);
        assert_eq!(one("<SCRIPT defer src='./lib/game-kit.js'></SCRIPT><script src=ready-sprites.js></script>"), ["lib/game-kit.js", "ready-sprites.js"]);
        for no in ["<script src=\"https://x.org/game-kit.js\"></script>", "<script src=\"../game-kit.js\"></script>", "<script src=\"/game-kit.js\"></script>", "<p>game-kit.js</p>", "<script src=\"my-game-kit.json\"></script>", "<script src=\"sprites.js\"></script>"] {
            assert!(one(no).is_empty(), "{no}");
        }
    }

    #[test]
    fn only_the_pieces_loaded_are_delivered() {
        let dir = tempfile::tempdir().unwrap();
        let folder = Folder { root: dir.path().canonicalize().unwrap(), never: vec![] };
        let screen: ScreenFile = Arc::new(|name| Some(format!("/* {name} */").into_bytes()));
        let page = folder.find("index.html").unwrap();
        let words = r#"<!-- <script src="game-map.js"></script> -->
            <script data-src="game-items.js"></script><script src="game-deck.js.bak"></script>
            <script src="game-turns.js?v=1"></script><script src="./lib/game-fight.js"></script>
            <script src="game-turns.js"></script><script src="ready-sounds.js"></script>"#;
        let made = beside(&folder, &screen, &page, words).unwrap();
        assert_eq!(made.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["game-turns.js", "lib/game-fight.js", "ready-sounds.js"]);
        assert_eq!(std::fs::read_to_string(&made[0].path).unwrap(), "/* libraries/game-turns.js */");
        assert!(is("my-game-map.js").is_empty());
    }

    #[test]
    fn it_lies_beside_the_page_and_is_never_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let folder = Folder { root: dir.path().canonicalize().unwrap(), never: vec![] };
        let screen: ScreenFile = Arc::new(|name| Some(format!("/* {name} */").into_bytes()));
        let words = "<script src=\"game-kit.js\"></script>";
        std::fs::create_dir(folder.root.join("frog")).unwrap();
        let page = folder.find("frog/index.html").unwrap();
        let made = beside(&folder, &screen, &page, words).unwrap().remove(0);
        assert_eq!(made.name, "frog/game-kit.js");
        let text = std::fs::read_to_string(&made.path).unwrap();
        assert!(text.starts_with("/*!\nThe game kit") && text.contains("makeGame({") && text.contains("Richard Davey"), "{}", &text[..200]);
        assert!(text.ends_with("*/\n/* libraries/phaser.js */\n/* libraries/game-kit.js */") && text.matches("*/").count() == 3);
        assert!(beside(&folder, &screen, &page, words).unwrap().is_empty(), "it is there already");
        assert!(beside(&folder, &screen, &folder.find("notes.md").unwrap(), words).unwrap().is_empty());
        let made = beside(&folder, &screen, &page, "<script src='ready-sprites.js'></script>").unwrap().remove(0);
        let text = std::fs::read_to_string(&made.path).unwrap();
        assert!(made.name == "frog/ready-sprites.js" && text.starts_with("/*!\nReady pixel pictures") && text.ends_with("*/\n/* libraries/ready-sprites.js */") && text.matches("*/").count() == 2, "{text}");
        let gone: ScreenFile = Arc::new(|_| None);
        assert!(beside(&folder, &gone, &folder.find("index.html").unwrap(), words).unwrap_err().contains("missing"));
    }
}
