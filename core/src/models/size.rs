//! How much local models hold, as the person chose it. Local models can hold far more than fits on a graphics
//! card, and the apps' own defaults are often very small. Only Ollama and LM Studio are told a size: Strata and
//! llama.cpp use the one that is set there, and Strata ignores another one.

use super::Model;
use crate::problem::{Problem, Result};
use crate::store::Store;
use serde::Deserialize;

/// Where the choice is saved. `src/settings/LocalMemory.tsx` has the same names.
const KEY: &str = "localMemory";

#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Size {
    /// About 40 pages.
    Normal,
    Large,
    Largest,
}

impl Size {
    pub const fn tokens(self) -> u64 {
        match self {
            Size::Normal => 16_384,
            Size::Large => 32_768,
            Size::Largest => 65_536,
        }
    }

    /// None when the person never chose.
    pub fn chosen(store: &Store) -> Result<Option<Size>> {
        Ok(store.setting(KEY)?.and_then(|v| serde_json::from_value(v).ok()))
    }
}

impl Model {
    /// The same model with the size the person chose, if its app can be told one.
    pub fn sized(mut self, size: Option<Size>) -> Model {
        if let (Some(size), Some(most)) = (size, self.most) {
            self.wanted = Some(size.tokens().min(most));
            self.memory = self.wanted;
        }
        self
    }

    /// Answers may be written at the same time only by the same model with the same size: another size loads it again.
    pub fn seat(&self) -> String {
        self.wanted.map_or(self.key.clone(), |n| format!("{} {n}", self.key))
    }
}

/// How the apps and the programs in them say that a model does not fit. The last ones are of graphics cards.
const NO_ROOM: [&str; 9] = [
    "requires more system memory",
    "insufficient system resources",
    "unable to load full model on gpu",
    "out of memory",
    "out-of-memory",
    "not enough memory",
    "insufficient memory",
    "out of device memory",
    "erroroutofdevicememory",
];

/// Says so when an app had no room for the model, because then a smaller size helps. Else it stays the same problem.
pub fn or_no_room(p: Problem) -> Problem {
    let said = p.detail.as_deref().unwrap_or_default().to_lowercase();
    if NO_ROOM.iter().any(|w| said.contains(w)) { Problem { code: "no_room".into(), ..p } } else { p }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn model(most: Option<u64>) -> Model {
        serde_json::from_value(json!({ "key": "a::b", "id": "b", "name": "b", "source": "a", "sourceName": "A", "place": "local",
            "vision": false, "efforts": [], "memory": 16_384, "most": most, "loaded": false })).unwrap()
    }

    #[test]
    fn a_model_gets_the_chosen_size_but_never_more_than_it_can_hold() {
        assert_eq!(model(Some(131_072)).sized(None).memory, Some(16_384));
        assert_eq!(model(Some(131_072)).sized(Some(Size::Large)).memory, Some(32_768));
        assert_eq!(model(Some(131_072)).sized(Some(Size::Largest)).wanted, Some(65_536));
        assert_eq!(model(Some(40_000)).sized(Some(Size::Largest)).memory, Some(40_000));
        // its app was not told a size, or did not say what the model can hold
        let other = model(None).sized(Some(Size::Largest));
        assert_eq!((other.memory, other.wanted), (Some(16_384), None));
    }

    #[test]
    fn another_size_does_not_write_beside_the_first() {
        let m = model(Some(131_072));
        assert_eq!(m.seat(), "a::b");
        assert_ne!(m.clone().sized(Some(Size::Normal)).seat(), m.sized(Some(Size::Large)).seat());
    }

    #[test]
    fn a_model_that_does_not_fit_is_told_from_other_trouble() {
        for said in ["model requires more system memory (21.4 GiB) than is available (9.8 GiB)",
            "llama-server reported out-of-memory during startup: vk::Device::allocateMemory: ErrorOutOfDeviceMemory",
            "Failed to load LLM. Error: Model loading was stopped due to insufficient system resources."] {
            assert_eq!(or_no_room(Problem::new("server_error").detail(said)).code, "no_room", "{said}");
        }
        let other = Problem::new("server_error").detail("llama runner process has terminated");
        assert_eq!(or_no_room(other.clone()), other);
    }
}
