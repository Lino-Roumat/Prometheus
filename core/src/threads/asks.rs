//! When Prometheus asks the person before a model does something with their conversations. They choose it in Settings.
//! It counts for conversations only: words that would go online, programs, GitHub and whole projects have questions of
//! their own.

use crate::problem::Result;
use crate::store::Store;
use serde_json::Value;

/// What it is saved as.
pub(crate) const KEY: &str = "askFirst";
/// From the fewest questions to the most.
pub(crate) const CHOICES: [&str; 3] = ["never", "create_and_delete", "always"];
pub(crate) const USUAL: &str = CHOICES[1];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Asks {
    Never,
    CreateAndDelete,
    Always,
}

/// What a model does with conversations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Deed {
    Create,
    /// Archiving too, because it takes them out of sight.
    Delete,
    /// Telling one that is there something, or giving it more to do.
    Message,
}

impl Asks {
    /// What can't be read asks for everything.
    fn read(saved: Option<&Value>) -> Asks {
        match saved.map_or(Some(USUAL), Value::as_str) {
            Some("never") => Asks::Never,
            Some("create_and_delete") => Asks::CreateAndDelete,
            _ => Asks::Always,
        }
    }

    pub fn before(self, deed: Deed) -> bool {
        match self {
            Asks::Never => false,
            Asks::CreateAndDelete => deed != Deed::Message,
            Asks::Always => true,
        }
    }
}

impl Store {
    pub(crate) fn asks(&self) -> Result<Asks> {
        Ok(Asks::read(self.setting(KEY)?.as_ref()))
    }
}

/// Whether the second of two choices asks less than the first.
pub(crate) fn looser(now: &str, then: &str) -> bool {
    let read = |s: &str| Asks::read(Some(&s.into()));
    read(then) < read(now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn each_choice_asks_for_what_it_says() {
        for (saved, create, delete, message) in [(json!("never"), false, false, false), (json!("create_and_delete"), true, true, false), (json!("always"), true, true, true), (json!("nevermore"), true, true, true), (json!(false), true, true, true)] {
            let a = Asks::read(Some(&saved));
            assert_eq!((a.before(Deed::Create), a.before(Deed::Delete), a.before(Deed::Message)), (create, delete, message), "{saved}");
        }
        assert_eq!(Asks::read(None), Asks::CreateAndDelete, "until the person chooses");
        assert!(looser("always", "never") && looser(USUAL, "never") && !looser("never", "always") && !looser("never", "never"));
    }
}
