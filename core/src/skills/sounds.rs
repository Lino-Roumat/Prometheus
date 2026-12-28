//! Ready sounds and music for games (`libraries/sounds`). A game made with the kit has them by itself. A model hears of
//! the others when the question is about something to be heard and there is a game, as with the pictures in
//! `pictures.rs`: every extra word leads a small model away.

use super::pictures::{game_in, paragraph, script_of};
use regex::Regex;
use std::sync::LazyLock;

/// How a page uses them by itself. Stands on top of the file that comes beside it in a project too.
pub static GUIDE: LazyLock<String> = LazyLock::new(|| format!(
    "sound('coin') plays a sound, once each time it is called. {MUSIC}\nThe page can only be heard after the player pressed something in it. sound.on = false makes all of it silent and is remembered, and sound.on tells how it is now.\nsound and music are also there as readySound and readyMusic, for a game that has something of its own with these names.\n\n{}\n\n{}",
    paragraph("Ready sounds:"), paragraph("In code, `sound("),
));
const MUSIC: &str = "music('dungeon') plays music that goes round, and music('') ends it. There are dungeon, adventure, boss, village, mystery and happy.";

fn about_sound(question: &str) -> bool {
    static SAYS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:sounds?|audio|sfx|musi\w+|tunes?|melod\w+|noises?|jingles?|soundtracks?|beeps?|chiptunes?|hear|loud\w*|sons?|bruit\w*|musique|ger[äa]usch\w*|kl[äa]ng\w*|t[öo]ne|sonid\w*|m[úu]sica|suon\w*)\b").unwrap()
    });
    /// "Sounds good" is no wish.
    static MEANT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:(?:that |it )?sounds? (?:good|great|fine|nice|right|like)|(?:son|sons) (?:jeu|h[ée]ros))\b").unwrap());
    SAYS.is_match(&MEANT.replace_all(question, ""))
}

/// What can happen in a game: words of a question about it, the sound that fits, and the line of a game where it happens.
fn moments() -> &'static [(Regex, &'static str, Regex)] {
    static ALL: LazyLock<Vec<(Regex, &'static str, Regex)>> = LazyLock::new(|| {
        // up to the end of the statement, without a remark behind it
        const VALUE: &str = r"(?:[^;\n(){}/]|/?\((?:[^()\n]|\([^()\n]*\))*\)|/[^;\n(){}/])+";
        let up = |names: &str| format!(r"(?i)((?:[\w$]+\.)*(?:{names})(?:\+\+|\s*\+=\s*{VALUE}))");
        let down = |names: &str| format!(r"(?i)((?:[\w$]+\.)*(?:{names})(?:--|\s*-=\s*{VALUE}))");
        [
            (r"coin|gold|money|loot|pick|collect|score|point|treasure|gem", "coin", up(r"\w*(?:gold|coins?|score|points?|money|loot|gems?)")),
            (r"level|stage|floor|door|stairs", "level", up(r"\w*(?:level|stage|floor|depth|wave|room)")),
            (r"heal|potion|drink|heart", "heal", up(r"\w*(?:hp|health|lives|life|hearts?)")),
            (r"hurt|damage|hit|attack|sword|fight|lives|life|enem", "hit", down(r"\w*(?:hp|health|lives|life|hearts?)")),
            (r"jump", "jump", format!(r"(?i)((?:[\w$]+\.)*(?:vy|dy|velocityY|speedY|ySpeed|vely)\s*=\s*-{VALUE})")),
        ].into_iter().map(|(asked, sound, line)| (Regex::new(&format!(r"(?i)\b(?:{asked})")).unwrap(), sound, Regex::new(&line).unwrap())).collect()
    });
    &ALL
}

/// A line of this game where something happens that the question is about, and what it becomes.
fn line_of(question: &str, game: &str) -> Option<(String, String)> {
    let call = if own(game, "sound") { "readySound" } else { "sound" };
    let with = |line: &str, sound: &str, happens: &Regex| {
        let part = happens.find(line).filter(|_| line.len() < 300)?;
        let (head, does, tail) = (&line[..part.start()], part.as_str().trim_end(), line[part.end()..].trim_start());
        // only what stands for itself can get something in front of it
        let alone = tail.is_empty() || tail.starts_with([';', '}']) || tail.starts_with("//");
        match head.trim_end().chars().last() {
            None | Some('{' | ';') if alone => Some(format!("{head}{call}('{sound}'); {}", &line[part.start()..])),
            Some(')') if alone => Some(format!("{head}{{ {call}('{sound}'); {does} }}{}{}", if tail.starts_with('/') { " " } else { "" }, tail.strip_prefix(';').unwrap_or(tail))),
            _ => None,
        }
    };
    let asked = moments().iter().filter(|m| m.0.is_match(question));
    asked.chain(moments()).find_map(|(_, sound, happens)| game.lines().find_map(|l| Some((l.trim().to_string(), with(l.trim(), sound, happens)?))))
}

/// The game has something of its own with this name.
fn own(game: &str, name: &str) -> bool {
    Regex::new(&format!(r"\b(?:function|const|let|var|class)\s+{name}\b")).unwrap().is_match(game)
}

/// Words to stand in front of a question about sounds in a chat with a game, see `pictures::hint`.
pub fn hint<'a>(question: &str, pages: impl DoubleEndedIterator<Item = &'a str>, folder: bool) -> Option<String> {
    if !about_sound(question) {
        return None;
    }
    let game = game_in(pages)?;
    let names = paragraph("Ready sounds:");
    if game.contains("makeGame(") {
        return Some(format!("[Prometheus has ready sounds and music. In makeGame, next to looks, such a line gives a sound to a piece or to what happens:\nsounds: {{ coin: 'gem', enemy: 'explosion', closed: 'off' }},\nThere are start, jump, coin, heart, key, enemy, hurt, spring, door, closed, step, box, goal, win, lose, and the names of the game's own pieces. In code, sound('laser') plays one.\nAnd this line gives it music: music: 'dungeon', with dungeon, adventure, boss, village, mystery or happy.\n{names}]"));
    }
    let (sound, music) = if own(game, "sound") { ("readySound", "readyMusic") } else { ("sound", if own(game, "music") { "readyMusic" } else { "music" }) };
    let mut out = format!("[Sounds and music for this game are ready. Load no file and make none with AudioContext. {sound}('coin') plays a sound, once each time it is called. {}", MUSIC.replace("music(", &format!("{music}(")));
    if folder && !game.contains("ready-sounds.js") {
        let own = script_of(game);
        out.push_str(&format!("\nThis line of the game\n{own}\nbecomes these two lines\n<script src=\"ready-sounds.js\"></script>\n{own}"));
    } else {
        out.push_str(&format!(" {sound} and {music} are there already, so add no script for them."));
    }
    if let Some((now, then)) = line_of(question, game) {
        out.push_str(&format!("\nChange only the lines where something happens. In this game such a line is\n{now}\nand it becomes\n{then}"));
    }
    out.push_str(&format!("\n{names}]"));
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: &str = "<canvas></canvas>\n<script>\nonkeydown = go\nif (near(chest)) {\n  gold += 5\n}\nif (hit) hero.hp -= e.power; else miss()\nconst more = level++\n</script>";

    #[test]
    fn only_a_question_about_something_to_hear_hears_of_them() {
        let ask = |q: &str| hint(q, ["hello", GAME].into_iter(), false);
        for yes in ["Add sounds", "Can it have music?", "It should beep when I take a coin", "Ajoute de la musique", "Mach Geräusche dazu"] {
            assert!(ask(yes).is_some_and(|w| w.contains("Ready sounds: jump")), "{yes}");
        }
        for no in ["That sounds good, go on", "Make the enemies faster", "hi", "Add a third level"] {
            assert_eq!(ask(no), None, "{no}");
        }
        assert_eq!(hint("Add music", ["<p>A page about cats</p>"].into_iter(), false), None);
        assert!(hint("Add music", ["<script>makeGame({})</script>"].into_iter(), false).unwrap().contains("next to looks"));
        assert!(GUIDE.contains("sound.make('meow'") && GUIDE.contains("Ready sounds: jump"));
    }

    #[test]
    fn it_names_the_line_of_the_game_where_it_happens() {
        let line = |q: &str| line_of(q, GAME).unwrap();
        assert_eq!(line("a sound when I find gold"), ("gold += 5".into(), "sound('coin'); gold += 5".into()));
        assert_eq!(line_of("a sound for the gold", "if (near) gold += (5 + hero.luck) / 2 // found").unwrap().1, "if (near) { sound('coin'); gold += (5 + hero.luck) / 2 } // found");
        assert_eq!(line("a sound when I am hit"), ("if (hit) hero.hp -= e.power; else miss()".into(), "if (hit) { sound('hit'); hero.hp -= e.power } else miss()".into()));
    }

    #[test]
    fn a_game_with_a_sound_of_its_own_keeps_it() {
        let game = format!("{GAME}<script>let sound = true; function music() {{}}</script>");
        let words = hint("Add a coin sound", [game.as_str()].into_iter(), true).unwrap();
        assert!(words.contains("readySound('coin'); gold += 5") && words.contains("readyMusic('dungeon')"), "{words}");
        assert!(words.contains("<script src=\"ready-sounds.js\"></script>\n<script>\n"));
    }
}
