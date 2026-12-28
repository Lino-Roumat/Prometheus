//! What a screen found out about a page that it opened, and how a model hears of it.

use crate::wire::Picture;
use serde::Deserialize;

/// How much of what the page says goes to the model, in letters.
pub const SEEN: usize = 1200;
pub const RETURNED: usize = 3000;
/// A picture of a screen, in letters.
const BIGGEST: usize = 1 << 20;

/// What a screen found out about a page.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Tried {
    pub trouble: Vec<String>,
    /// What it wanted from the internet, which is closed there.
    pub blocked: Vec<String>,
    /// The words on it at the end.
    pub seen: String,
    /// Whether its drawings changed at the end. None when it has none that can be compared.
    pub moves: Option<bool>,
    /// What the model's script gave back, or why it broke off.
    pub returned: Option<String>,
    pub broke: Option<String>,
    /// How its biggest drawing looked at the end, as an address that holds all of it.
    picture: Option<String>,
}

impl Tried {
    /// For a model that can see. Only what a screen makes is taken, and only as big as that.
    pub fn picture(&self) -> Option<Picture> {
        let base64 = self.picture.as_ref()?.strip_prefix("data:image/jpeg;base64,")?;
        (base64.len() < BIGGEST && base64.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))).then(|| Picture { mime: "image/jpeg".into(), base64: base64.into() })
    }
}

pub fn cut(text: &str, letters: usize) -> String {
    let text = text.trim();
    if text.chars().count() <= letters { text.into() } else { format!("{} …", text.chars().take(letters).collect::<String>()) }
}

/// A blocked request cannot explain away an independent error.
pub fn told(page: &str, scripted: bool, t: &Tried) -> (String, bool) {
    let mut out = vec![];
    let trouble: String = t.trouble.iter().map(|w| format!("\n- {w}")).collect();
    let outside = t.blocked.join(", ");
    let well = t.trouble.is_empty() && t.broke.is_none();
    if well && t.blocked.is_empty() {
        let did = if scripted { "" } else { " Its buttons and keys were pressed twice." };
        out.push(format!("{page} was opened, and nothing broke.{did}"));
    } else if !t.trouble.is_empty() {
        out.push(format!("{page} was opened, and this went wrong:{trouble}"));
    } else {
        out.push(format!("{page} was opened, but the check was incomplete."));
    }
    if !outside.is_empty() {
        out.push(format!("The offline test blocked {outside}. Report that limitation separately."));
    }
    if let Some(r) = &t.returned {
        out.push(format!("Your script returned: {}", cut(r, RETURNED)));
    }
    if let Some(b) = &t.broke {
        out.push(format!("Your script broke off: {}. The mistake can be in the script or in the page.", cut(b, RETURNED)));
    }
    if !t.seen.trim().is_empty() {
        out.push(format!("It shows: {}", cut(&t.seen, SEEN)));
    }
    match t.moves {
        Some(true) => out.push("Its drawing moves.".into()),
        Some(false) => out.push("Its drawing stood still at the end.".into()),
        None => {}
    }
    if !well {
        out.push("Repair it, then try it again.".into());
    } else if !scripted && t.blocked.is_empty() {
        out.push("This doesn't show whether it does what it should. Play it with script to see that.".into());
    }
    (out.join("\n"), well)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_model_hears_what_went_wrong_and_what_is_not_known() {
        let fine = Tried { seen: "Score: 0".into(), moves: Some(false), ..Tried::default() };
        let (said, well) = told("game.html", false, &fine);
        assert!(well && said.contains("nothing broke. Its buttons") && said.contains("It shows: Score: 0") && said.contains("stood still") && said.contains("with script"), "{said}");
        let bad = Tried { trouble: vec!["x is not defined (game.js, line 3)".into()], ..Tried::default() };
        let (said, well) = told("game.html", false, &bad);
        assert!(!well && said.contains("\n- x is not defined (game.js, line 3)") && said.ends_with("Repair it, then try it again."), "{said}");
        // without the internet it can't be judged
        let (said, well) = told("map.html", false, &Tried { blocked: vec!["https://maps.example.com/a.js".into()], ..bad });
        assert!(!well && said.contains("offline test blocked") && !said.contains("nothing broke"), "{said}");
        let (said, _) = told("map.html", false, &Tried { blocked: vec!["a.png".into()], ..Tried::default() });
        assert!(said.contains("incomplete") && !said.contains("nothing broke"));
        let (said, well) = told("game.html", true, &Tried { returned: Some("{\"score\":3}".into()), ..Tried::default() });
        assert!(well && said.contains("returned: {\"score\":3}") && !said.contains("pressed"), "{said}");
        assert!(!told("game.html", true, &Tried { broke: Some("Nothing fits #go".into()), ..Tried::default() }).1);
    }
}
