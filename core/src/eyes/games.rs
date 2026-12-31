//! Which of the pages an answer made are games. Playing every page would only make people wait.

use crate::store::{Message, Step};
use regex::{Regex, RegexSet};
use serde::Deserialize;
use std::sync::LazyLock;

/// A page of an answer, as a screen put it together.
#[derive(Deserialize, Clone, Debug)]
pub struct MadePage {
    pub name: String,
    /// All of it, with the scripts and styles that stand in files of their own.
    pub html: String,
    /// It is a file of the project, and not a part of a conversation.
    #[serde(default)]
    pub file: bool,
    /// The last change to it could not be put in, because these lines are not in it.
    #[serde(default)]
    pub lost: Option<String>,
}

const PAGES: [&str; 4] = ["html", "jsx", "tsx", "xml"];

/// It holds a change to something from before. Models leave out its first mark now and then, see `src/panel/edits.ts`.
pub fn has_edit(words: &str) -> bool {
    words.contains("<<<<<<< SEARCH") || words.contains(">>>>>>> REPLACE")
}

/// It holds a page, or a change to something.
pub fn has_page(answer: &str) -> bool {
    has_edit(answer) || has_block(answer, &PAGES)
}

/// It holds a code block in one of these languages. Some models begin it right behind a sentence, see `src/panel/find.ts`.
pub fn has_block(answer: &str, languages: &[&str]) -> bool {
    let mut lines = answer.lines().peekable();
    while let Some(line) = lines.next() {
        let Some((words, block)) = line.rsplit_once("```") else { continue };
        let named = languages.iter().any(|p| block.trim_start().get(..p.len()).is_some_and(|b| b.eq_ignore_ascii_case(p)));
        // behind a sentence it can also be words about a page
        if named && (words.trim_matches([' ', '`']).is_empty() || lines.peek().is_some_and(|next| next.trim_start().starts_with('<'))) {
            return true;
        }
    }
    false
}

/// A chat with a game in its words, however it was made.
pub fn has_game(history: &[Message]) -> bool {
    history.iter().any(|m| m.role == "assistant" && has_page(&m.body) && is_game(&m.body))
}

/// The project's file a step changed or made.
fn file(s: &Step) -> Option<&str> {
    match s.shown["did"].as_str()? {
        "change" if s.shown["same"] != true => s.shown["file"].as_str(),
        "add" => s.shown["go"]["file"].as_str(),
        _ => None,
    }
}

/// It changed something with a tool for files, whether that is a file of the project or a creation.
pub fn has_change(steps: &[Step]) -> bool {
    steps.iter().any(|s| file(s).is_some() || (s.shown["version"].is_string() && s.shown["did"] == "change" && s.shown["same"] != true))
}

/// The project's files this answer changed, by id.
pub fn changed(steps: &[Step]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for id in steps.iter().filter_map(file) {
        if !out.iter().any(|o| o == id) {
            out.push(id.into());
        }
    }
    out
}

/// It is made with a library for games. Or it draws and listens to keys, or listens to keys and speaks like a game.
pub fn is_game(html: &str) -> bool {
    static MADE_WITH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bPhaser\s*\.\s*Game\b|\bkaboom\s*\(|\bkaplay\s*\(|\bgame-(?:map|turns|fight|deck|items|story)\.js\b").unwrap());
    static KEYS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bon?key(?:down|up|press)\b|\bkey(?:down|up|press)\b").unwrap());
    static TOUCH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:on)?(?:pointer|mouse|touch)(?:down|start|move)\b|\b(?:on)?click\b").unwrap());
    static DRAWS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)<canvas\b|createElement\(\s*.canvas|\bTHREE\.").unwrap());
    static SPEAKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:game ?over|high ?score|your score|score|enem(?:y|ies)|player|dungeon|lives|level up|you (?:win|won|lose|lost|died))\b").unwrap());
    if MADE_WITH.is_match(html) {
        return true;
    }
    let speaks = SPEAKS.is_match(html);
    (KEYS.is_match(html) && (DRAWS.is_match(html) || speaks)) || (speaks && DRAWS.is_match(html) && TOUCH.is_match(html))
}

/// Worth playing before its answer ends. Besides the games above these are games made of buttons, such as cards or
/// noughts and crosses: they have no drawing and no keys, so only their words tell. One word alone says little, because a
/// table has players and a score too. `isGame` in `core/src/tryout.js` reads the same words on the screen.
pub fn to_play(html: &str) -> bool {
    static SURE: LazyLock<RegexSet> = LazyLock::new(|| RegexSet::new([
        r"(?i)\bgame ?over\b", r"(?i)\bplay ?again\b|\b(?:new|restart) ?(?:game|run)\b", r"(?i)\b(?:end|your|next|enemy) ?turn\b|'s turn\b",
        r"(?i)\b(?:draw|discard) ?pile\b", r"(?i)\benem(?:y|ies)", r"(?i)\bhigh ?score\b", r"(?i)\byou (?:win|won|lose|lost|died)\b",
    ]).unwrap());
    static MAYBE: LazyLock<RegexSet> = LazyLock::new(|| RegexSet::new([
        r"(?i)\bplayers?\b", r"(?i)\bscore\b", r"(?i)\blives\b", r"(?i)\blevel ?up\b", r"(?i)\bdungeon\b", r"(?i)\bdeck\b", r"(?i)\bboss\b",
        r"(?i)\bmonsters?\b", r"(?i)\b(?:max ?)?hp\b", r"(?i)\bmoves\b", r"(?i)\b(?:victory|defeat)\b", r"(?i)\b(?:wins|draw)!", r"(?i)\bopponent\b",
    ]).unwrap());
    static PRESSED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:on)?(?:click|pointerdown|mousedown|touchstart)\b").unwrap());
    let sure = SURE.matches(html).iter().count();
    is_game(html) || (PRESSED.is_match(html) && sure > 0 && sure + MAYBE.matches(html).iter().count() > 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn games_are_told_from_other_pages() {
        for game in [
            "<script src=\"game-map.js\"></script><script>GameMap.create(3)</script>",
            "<script>new Phaser.Game({})</script>",
            "<canvas id=c></canvas><script>addEventListener('keydown', go)</script>",
            // a dungeon made of plain boxes
            "<div id=map></div><script>document.onkeydown = move; let player = { hp: 10 }</script>",
            "<canvas></canvas><p>Score: 0</p><script>c.onclick = shoot</script>",
        ] {
            assert!(is_game(game), "{game}");
        }
        for other in [
            "<h1>Our level of service</h1>",
            "<input onkeydown=\"add(event)\"><ul></ul>",
            "<canvas></canvas><script>c.addEventListener('mousemove', show)</script>",
            "<table><tr><th>Player<th>Score</table><script>th.onclick = sort</script>",
        ] {
            assert!(!is_game(other), "{other}");
        }
    }

    #[test]
    fn a_game_made_of_buttons_is_played_too() {
        for game in [
            // the beginning of a card game by Qwen4, which nobody told that it doesn't start
            "<div id=enemy></div><button onclick=\"endTurn()\">End Turn</button><p>Draw pile</p><script>log('Fight!')</script>",
            "<script>cell.addEventListener('click', put); say(`Player ${now}'s turn`)</script>",
            "<button onClick={flip}>?</button><p>Moves: {n}</p><button>New game</button>",
        ] {
            assert!(!is_game(game) && to_play(game), "{game}");
        }
        for other in [
            "<h1>Our level of service</h1>",
            "<table><tr><th>Player<th>Score</table><script>th.onclick = sort</script>",
            "<button onclick=add()>Add</button><p>Budget left this month, your next turn to pay: rent</p>",
            "<nav onclick=open()></nav><p>She lives in Bonn, and her boss is a music player.</p>",
            "<h1>You won a prize, read more</h1>",
        ] {
            assert!(!to_play(other), "{other}");
        }
        assert!(to_play("<canvas></canvas><script>onkeydown = go</script>"));
    }

    #[test]
    fn an_answer_without_a_page_asks_nobody() {
        assert!(has_page("Here:\n```html game.html\n<p>") && has_page("```html\n<<<<<<< SEARCH\na\n=======\nb"));
        assert!(has_page("```js\na\n=======\nb\n>>>>>>> REPLACE\n```"));
        // Qwen4 began a whole app right behind its sentence
        assert!(has_page("All in one file: ```html\n<!doctype html>\n<p>"));
        assert!(!has_page("Use ```html in your text.\n```python\nprint(1)\n```"));
    }
}
