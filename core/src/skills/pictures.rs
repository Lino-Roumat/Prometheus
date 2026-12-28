//! Ready pixel pictures (`libraries/sprites`) for games that were not begun with the skill, such as those from before
//! there was a kit. A model only hears of them when there is a game and the question is about how it looks: every
//! extra word leads a small model away.

use crate::eyes::is_game;
use regex::Regex;
use std::sync::LazyLock;

static SKILL: LazyLock<String> = LazyLock::new(|| include_str!("../../skills/make-a-game/SKILL.md").replace("\r\n", "\n"));

/// The paragraph of the skill that begins so.
fn line(begins: &str) -> &'static str {
    SKILL.lines().find(|l| l.starts_with(begins)).unwrap_or("")
}

const PAGE: &str = "sprite('knight') gives a small canvas of 16 by 16 pixels, and sprite('slime', 'purple') one in another colour. Draw it on a canvas with sharp pixels:\n\nctx.imageSmoothingEnabled = false\nctx.drawImage(sprite('knight'), x, y, 48, 48)\n\nWithout a canvas: img.src = sprite.url('potion'), and the style image-rendering: pixelated.\nWith Phaser: this.textures.addCanvas('hero', sprite('knight')) in create, then this.add.sprite(x, y, 'hero').setScale(3), and pixelArt: true in the config.";

/// How a page uses them by itself. Stands on top of the file that comes beside it in a project too.
pub static GUIDE: LazyLock<String> = LazyLock::new(|| format!("{PAGE}\n\n{}\n\n{}\n\n{}", line("Ready pictures:"), line("Colours:"), own()));

fn own() -> &'static str {
    let from = SKILL.find("**A picture of your own:**").unwrap_or(0);
    let to = SKILL[from..].find("\n\n**words:**").map_or(from, |n| from + n);
    &SKILL[from..to]
}

/// It asks how something looks, or for something there is a picture of.
fn about_looks(question: &str) -> bool {
    static SAYS: LazyLock<Regex> = LazyLock::new(|| {
        let names: Vec<&str> = line("Ready pictures:").trim_start_matches("Ready pictures:").trim_end_matches('.').split(',').map(str::trim).filter(|n| !n.is_empty()).collect();
        let more = "sprites?|pixel\\w*|pictures?|images?|bild\\w*|graphi\\w+|grafi\\w+|textures?|artwork|art style|pixel ?art|looks? (?:like|better|nicer|good|bad|ugly)|ugly|prett\\w+|wizards?|orcs?|demons?|treasures?|bones|trees?";
        Regex::new(&format!(r"(?i)\b(?:{more}|(?:{})s?)\b", names.join("|"))).unwrap()
    });
    SAYS.is_match(question)
}

/// Words for a question in a chat with a game that has no guide yet. `pages` is where the game may be: what was said
/// before, and the files of the project. `able` is a model that can draw as well.
pub fn hint<'a>(question: &str, mut pages: impl Iterator<Item = &'a str>, able: bool) -> Option<String> {
    if !about_looks(question) {
        return None;
    }
    let game = pages.find(|p| is_game(p))?;
    let names = format!("{}\n{}", line("Ready pictures:"), line("Colours:"));
    let own = if able { format!("\n\n{}", own()) } else { String::new() };
    Some(if game.contains("makeGame(") {
        format!("[In looks of makeGame each piece can be a ready pixel picture, with a colour if you like, such as hero: 'knight', enemy: 'slime purple' or back: 'floor black'. {names}{own}]")
    } else {
        format!("[Ready pixel pictures come with Prometheus. Use them in the game when they fit. Put <script src=\"ready-sprites.js\"></script> in front of its own script, without writing that file. Then {PAGE}\n\n{names}{own}]")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD: &str = "```html\n<canvas id=c></canvas><script>addEventListener('keydown', go); let score = 0</script>\n```";

    #[test]
    fn the_guide_comes_from_the_skill() {
        assert!(line("Ready pictures:").contains("knight, mage") && line("Colours:").contains("purple"));
        assert!(own().contains("sprite.make('mushroom'") && own().ends_with("then a sign is better."), "{}", own());
        assert!(GUIDE.contains("drawImage") && GUIDE.contains("barrel."));
    }

    #[test]
    fn only_a_question_about_looks_in_a_chat_with_a_game_hears_of_them() {
        let ask = |q: &str, page: &'static str| hint(q, ["hello", page].into_iter(), false);
        for yes in ["Use the ready sprites", "Can the enemies be skeletons?", "Make it look better", "The hero should be a wizard", "Add a chest with gold", "Faire du pixel art"] {
            assert!(ask(yes, OLD).is_some_and(|w| w.contains("ready-sprites.js") && !w.contains("sprite.make")), "{yes}");
        }
        for no in ["Make the enemies faster", "hi", "Add a third level"] {
            assert_eq!(ask(no, OLD), None, "{no}");
        }
        assert_eq!(ask("Use the ready sprites", "<p>A page about cats</p>"), None);
        assert!(ask("Make the hero a knight", "<script>makeGame({ kind: 'jump' })</script>").is_some_and(|w| w.contains("looks of makeGame") && !w.contains("ready-sprites.js")));
        assert!(hint("Draw a frog picture", [OLD].into_iter(), true).unwrap().contains("sprite.make"));
    }
}
