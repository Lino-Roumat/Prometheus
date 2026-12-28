//! The kit that games are made with (`libraries/kit`), as a file of the project. A page of a project may only use what
//! lies beside it, and a model can't write a file of this size. So when it writes a page that counts on the kit, the kit
//! comes along by itself. It holds Phaser too, so the game runs anywhere, also without Prometheus and without internet.

use super::place::{Folder, Place};
use regex::Regex;
use std::sync::{Arc, LazyLock};

pub const KIT: &str = "game-kit.js";
/// Finds a file of the interface, where the libraries are.
pub type ScreenFile = Arc<dyn Fn(&str) -> Option<Vec<u8>> + Send + Sync>;

/// Its guide goes on top, for whoever goes on with the game in another program.
static GUIDE: LazyLock<String> = LazyLock::new(|| {
    let skill = include_str!("../../skills/make-a-game/SKILL.md").replace("\r\n", "\n");
    let guide = skill.split_once("\n# The kit\n").map_or("", |(_, g)| g).trim().replace("*/", "* /");
    format!("/*!\nThe game kit of Prometheus, with Phaser 4 inside. Don't change this file. How to use it:\n\n{guide}\n\n\nPhaser:\n{}*/\n", include_str!("../../skills/make-a-game/PHASER-LICENSE").replace("\r\n", "\n"))
});

/// Where the page expects the kit, as the page writes it.
fn wanted(page: &str) -> Option<&str> {
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)<script\b[^>]*\bsrc\s*=\s*["']?(?:\./)*((?:[\w-]+/)*game-kit\.js)\b"#).unwrap());
    TAG.captures(page).and_then(|c| c.get(1)).map(|m| m.as_str())
}

/// Puts it beside a page that was just written, unless something lies there already. Returns its place.
pub fn beside(folder: &Folder, screen: &ScreenFile, page: &Place, words: &str) -> Result<Option<Place>, String> {
    let Some(asked) = wanted(words).filter(|_| page.inside && super::show::is_page(&page.name)) else { return Ok(None) };
    let home = page.name.rsplit_once('/').map_or(String::new(), |(f, _)| format!("{f}/"));
    let place = folder.find(&format!("{home}{asked}"))?;
    if !place.inside || super::session::exists(&place.path) {
        return Ok(None);
    }
    let Some((phaser, kit)) = screen("libraries/phaser.js").zip(screen("libraries/game-kit.js")) else {
        return Err(format!("{asked} is missing here, so the game can't run in this project."));
    };
    let all = [GUIDE.as_bytes(), &phaser, b"\n", &kit].concat();
    let written = place.path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(&place.path, all));
    written.map_err(|e| super::text::why(&place.name, &e))?;
    Ok(Some(place))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_page_that_asks_for_it_gets_it() {
        assert_eq!(wanted("<title>x</title>\n<script src=\"game-kit.js\"></script>"), Some(KIT));
        assert_eq!(wanted("<SCRIPT defer src='./lib/game-kit.js'></SCRIPT>"), Some("lib/game-kit.js"));
        for no in ["<script src=\"https://x.org/game-kit.js\"></script>", "<script src=\"../game-kit.js\"></script>", "<script src=\"/game-kit.js\"></script>", "<p>game-kit.js</p>", "<script src=\"my-game-kit.json\"></script>"] {
            assert_eq!(wanted(no), None, "{no}");
        }
    }

    #[test]
    fn it_lies_beside_the_page_and_is_never_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let folder = Folder { root: dir.path().canonicalize().unwrap(), never: vec![] };
        let screen: ScreenFile = Arc::new(|name| Some(format!("/* {name} */").into_bytes()));
        let words = "<script src=\"game-kit.js\"></script>";
        std::fs::create_dir(folder.root.join("frog")).unwrap();
        let page = folder.find("frog/index.html").unwrap();
        let made = beside(&folder, &screen, &page, words).unwrap().unwrap();
        assert_eq!(made.name, "frog/game-kit.js");
        let text = std::fs::read_to_string(&made.path).unwrap();
        assert!(text.starts_with("/*!\nThe game kit") && text.contains("makeGame({") && text.contains("Richard Davey"), "{}", &text[..200]);
        assert!(text.ends_with("*/\n/* libraries/phaser.js */\n/* libraries/game-kit.js */") && text.matches("*/").count() == 3);
        assert!(beside(&folder, &screen, &page, words).unwrap().is_none(), "it is there already");
        assert!(beside(&folder, &screen, &folder.find("notes.md").unwrap(), words).unwrap().is_none());
        let gone: ScreenFile = Arc::new(|_| None);
        assert!(beside(&folder, &gone, &folder.find("index.html").unwrap(), words).unwrap_err().contains("missing"));
    }
}
