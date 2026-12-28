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

/// Words for music, and for sounds of any kind.
const MUSICAL: &str = r"musi\w+|tunes?|melod\w+|soundtracks?|chiptunes?|m[úu]sica";
fn about_music(question: &str) -> bool {
    static SAYS: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"(?i)\b(?:{MUSICAL}|audio)\b")).unwrap());
    SAYS.is_match(question)
}
fn about_sound(question: &str) -> bool {
    static SAYS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:sounds?|audio|sfx|noises?|jingles?|beeps?|hear|loud\w*|sons?|bruit\w*|ger[äa]usch\w*|kl[äa]ng\w*|t[öo]ne|sonid\w*|suon\w*)\b").unwrap()
    });
    /// "Sounds good" is no wish.
    static MEANT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(?:(?:that |it )?sounds? (?:good|great|fine|nice|right|like)|(?:son|sons) (?:jeu|h[ée]ros))\b").unwrap());
    SAYS.is_match(&MEANT.replace_all(question, ""))
}

/// Something that can happen in a game: words of a question about it, the sound that fits, and the part of a line of the
/// game where it happens.
struct Moment {
    asked: Regex,
    sound: &'static str,
    line: Regex,
}
static MOMENTS: LazyLock<Vec<Moment>> = LazyLock::new(|| {
    // up to the end of the statement, without a remark behind it
    const VALUE: &str = r"(?:[^;\n(){}/]|/?\((?:[^()\n]|\([^()\n]*\))*\)|/[^;\n(){}/])+";
    const LIFE: &str = r"\w*(?:hp|health|lives|life|hearts?)";
    const HERO: &str = r"(?:this\.)?(?:(?:hero|player)\w*\.)*(?:hero|player)?";
    let up = |names: &str| format!(r"(?:[\w$]+\.)*(?:{names})(?:\+\+|\s*\+=\s*{VALUE})");
    let down = |of: &str| format!(r"(?:{of}{LIFE})(?:--|\s*-=\s*{VALUE})");
    [
        (r"coin|gold|money|loot|pick|collect|score|point|treasure|gem", "coin", up(r"\w*(?:gold|coins?|score|points?|money|loot|gems?)")),
        (r"hurt|damage|hit|lives|life|die", "hurt", down(&format!(r"(?:^|[\s;{{(]){HERO}"))),
        (r"enem|foe|monster|attack|sword|fight|hit", "hit", down(r"(?:[\w$]+\.)+")),
        (r"heal|potion|drink|heart", "heal", format!(r"{}|(?:[\w$]+\.)*{LIFE}\s*=\s*Math\.min\({VALUE}\)", up(LIFE))),
        (r"level|stage|floor|door|stairs", "level", up(r"\w*(?:level|stage|floor|depth|wave|room)")),
        (r"jump", "jump", format!(r"(?:[\w$]+\.)*(?:vy|dy|velocityY|speedY|ySpeed|vely)\s*=\s*-{VALUE}")),
    ].into_iter().map(|(asked, sound, line)| Moment { asked: Regex::new(&format!(r"(?i)\b(?:{asked})")).unwrap(), sound, line: Regex::new(&format!("(?i){line}")).unwrap() }).collect()
});

/// Lines of this game and what they become: the one the question is about, or else one for each thing that happens.
fn lines_of(question: &str, game: &str) -> Vec<(String, String)> {
    let call = if own(game, "sound") { "readySound" } else { "sound" };
    let with = |line: &str, m: &Moment| {
        let part = m.line.find(line).filter(|_| line.len() < 300)?;
        let from = part.start() + part.as_str().len() - part.as_str().trim_start_matches([' ', ';', '{', '(']).len();
        // the hero is hurt, everybody else is hit
        if m.sound == "hit" && ["hero", "player", "this.hero", "this.player"].iter().any(|h| line[from..].starts_with(h)) {
            return None;
        }
        let (head, does, tail) = (&line[..from], line[from..part.end()].trim_end(), line[part.end()..].trim_start());
        // only what stands for itself can get something in front of it
        let alone = tail.is_empty() || tail.starts_with([';', '}']) || tail.starts_with("//");
        match head.trim_end().chars().last() {
            None | Some('{' | ';') if alone => Some(format!("{head}{call}('{}'); {}", m.sound, &line[from..])),
            Some(')') if alone => Some(format!("{head}{{ {call}('{}'); {does} }}{}{}", m.sound, if tail.starts_with('/') { " " } else { "" }, tail.strip_prefix(';').unwrap_or(tail))),
            _ => None,
        }
    };
    let line = |m: &Moment| game.lines().map(str::trim).filter(|l| game.matches(l).count() == 1).find_map(|l| Some((l.to_string(), with(l, m)?)));
    let mut asked: Vec<_> = MOMENTS.iter().map(|m| (m.asked.find_iter(question).count(), m)).filter(|(n, _)| *n > 0).collect();
    if !asked.is_empty() {
        asked.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
        return asked.into_iter().find_map(|(_, m)| line(m)).into_iter().collect();
    }
    let mut all: Vec<(String, String)> = vec![];
    for one in MOMENTS.iter().filter_map(line) {
        if !all.iter().any(|(now, _)| *now == one.0) {
            all.push(one);
        }
    }
    all
}

/// The first line of the script, when it is there only once.
fn first_line(game: &str) -> Option<&str> {
    let line = game.split_once(script_of(game))?.1.lines().map(str::trim).find(|l| !l.is_empty())?;
    (line.len() < 300 && !line.contains("</script") && game.matches(line).count() == 1).then_some(line)
}

/// Where sounds and music stand in a game of the kit, shown with a line of this game.
fn in_kit(game: &str) -> String {
    let line = |what: &str| game.lines().map(str::trim).find(|l| l.starts_with(what) && l.ends_with(','));
    let (sounds, music, looks) = (line("sounds:"), line("music:"), line("looks:"));
    let open = sounds.and_then(|l| Some(l.strip_suffix("},")?.trim_end().trim_end_matches(','))).filter(|l| l.starts_with("sounds: {"));
    match (sounds, music.or(looks)) {
        (Some(now), _) if let Some(open) = open => format!("To give the door a sound, its line\n{now}\nbecomes\n{open}{} door: 'bell' }},", if open.ends_with('{') { "" } else { "," }),
        (None, Some(now)) => format!("To give a sound to a coin and to the door, its line\n{now}\nbecomes these two lines\n{now}\nsounds: {{ coin: 'gem', door: 'bell' }},"),
        _ => "In makeGame, next to looks, stands sounds: { coin: 'gem', door: 'bell' }, and music: 'dungeon',".into(),
    }
}

/// The game has something of its own with this name.
fn own(game: &str, name: &str) -> bool {
    Regex::new(&format!(r"\b(?:function|const|let|var|class)\s+{name}\b")).unwrap().is_match(game)
}

/// Words to stand in front of a question about sounds in a chat with a game, see `pictures::hint`.
pub fn hint<'a>(question: &str, pages: impl DoubleEndedIterator<Item = &'a str>, folder: bool) -> Option<String> {
    let (sounds, tune) = (about_sound(question), about_music(question));
    if !sounds && !tune {
        return None;
    }
    let game = game_in(pages)?;
    let names = paragraph("Ready sounds:");
    if game.contains("makeGame(") {
        return Some(format!("[Prometheus has ready sounds and music, and this game plays them by itself. {}\nA sound can be given to start, jump, coin, heart, key, enemy, hurt, spring, door, closed, step, box, goal, win, lose, and to the names of the game's own pieces. 'off' is silence. In code, sound('laser') plays one.\nMusic is dungeon, adventure, boss, village, mystery or happy, or '' for none.\n{names}]", in_kit(game)));
    }
    let (sound, music) = if own(game, "sound") { ("readySound", "readyMusic") } else { ("sound", if own(game, "music") { "readyMusic" } else { "music" }) };
    let mut out = format!("[Sounds and music for this game are ready. Load no file and make none with AudioContext. {sound}('coin') plays a sound, once each time it is called. {}", MUSIC.replace("music(", &format!("{music}(")));
    if folder && !game.contains("ready-sounds.js") {
        let own = script_of(game);
        out.push_str(&format!("\nThis line of the game\n{own}\nbecomes these two lines\n<script src=\"ready-sounds.js\"></script>\n{own}"));
    } else {
        out.push_str(&format!(" {sound} and {music} are there already, so add no script for them."));
    }
    if let Some(first) = first_line(game).filter(|_| tune) {
        out.push_str(&format!("\nMusic begins at the top of the script. This line of the game\n{first}\nbecomes these two lines\n{music}('dungeon')\n{first}"));
    }
    let lines = if sounds { lines_of(question, game) } else { vec![] };
    if !lines.is_empty() {
        let all: Vec<_> = lines.iter().map(|(now, then)| format!("{now}\nbecomes\n{then}")).collect();
        out.push_str(&format!("\nFor sounds change only the lines where something happens, each by itself. In this game\n{}", all.join("\n\n")));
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
        let kit = |lines: &str| in_kit(&format!("<script>\nmakeGame({{\n  {lines}\n}})</script>"));
        assert!(kit("music: 'happy',").ends_with("\nmusic: 'happy',\nbecomes these two lines\nmusic: 'happy',\nsounds: { coin: 'gem', door: 'bell' },"));
        assert!(kit("music: 'happy',\n  sounds: { coin: 'gem' },").ends_with("\nsounds: { coin: 'gem' },\nbecomes\nsounds: { coin: 'gem', door: 'bell' },"));
        assert!(GUIDE.contains("sound.make('meow'") && GUIDE.contains("Ready sounds: jump"));
    }

    #[test]
    fn it_names_the_line_of_the_game_where_it_happens() {
        let line = |q: &str| lines_of(q, GAME).pop().unwrap();
        assert_eq!(line("a sound when I find gold"), ("gold += 5".into(), "sound('coin'); gold += 5".into()));
        assert_eq!(lines_of("a sound for the gold", "if (near) gold += (5 + hero.luck) / 2 // found")[0].1, "if (near) { sound('coin'); gold += (5 + hero.luck) / 2 } // found");
        assert_eq!(line("a sound when I am hit"), ("if (hit) hero.hp -= e.power; else miss()".into(), "if (hit) { sound('hurt'); hero.hp -= e.power } else miss()".into()));
        let fight = "foe.hp -= hero.attack\nhero.hp -= foe.attack\nif (drinks) hero.hp = Math.min(hero.max, hero.hp + 8)\n{ floor++; next() }";
        let becomes = |q: &str| lines_of(q, fight).into_iter().map(|(_, then)| then).collect::<Vec<_>>();
        assert_eq!(becomes("a sound when I hit an enemy"), ["sound('hit'); foe.hp -= hero.attack"]);
        // no word of what it is about, so all of them
        assert_eq!(becomes("Add sounds"), ["sound('hurt'); hero.hp -= foe.attack", "sound('hit'); foe.hp -= hero.attack", "if (drinks) { sound('heal'); hero.hp = Math.min(hero.max, hero.hp + 8) }", "{ sound('level'); floor++; next() }"]);
    }

    #[test]
    fn music_begins_at_the_top() {
        let words = |q: &str| hint(q, [GAME].into_iter(), false).unwrap();
        assert!(words("Add music").contains("\nonkeydown = go\nbecomes these two lines\nmusic('dungeon')\nonkeydown = go"));
        assert!(!words("Add music").contains("For sounds"));
        assert!(!words("Add sounds").contains("Music begins"));
        assert!(words("Add music and sounds").contains("Music begins") && words("Add music and sounds").contains("\nbecomes\nsound('coin'); gold += 5"));
    }

    #[test]
    fn a_game_with_a_sound_of_its_own_keeps_it() {
        let game = format!("{GAME}<script>let sound = true; function music() {{}}</script>");
        let words = hint("Add a coin sound", [game.as_str()].into_iter(), true).unwrap();
        assert!(words.contains("readySound('coin'); gold += 5") && words.contains("readyMusic('dungeon')"), "{words}");
        assert!(words.contains("<script src=\"ready-sounds.js\"></script>\n<script>\n"));
    }
}
