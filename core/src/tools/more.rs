//! Tools that wait until they are needed. A model reads the description of every tool before its first word, which
//! takes a small one on this PC up to minutes, and costs it some of its attention. In a project's folder the work is
//! with files, so whatever is for something else waits behind one small tool.

use super::{At, Deed, Outcome, Tool, ToolSpec, Tools};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard};

pub(crate) const MORE: &str = "more_tools";

/// Tools that belong together, and what they are for.
pub(crate) struct Kit {
    pub name: &'static str,
    /// When the model needs them. Try any change on a real small model.
    pub about: &'static str,
    pub tools: Tools,
}

struct Kits {
    waiting: Vec<Kit>,
    /// Those that were just asked for, until the answer takes them.
    fresh: Tools,
}

pub(crate) struct More {
    now: Mutex<Kits>,
    /// Those that are not there from the beginning, to be told when the answer is over.
    all: Tools,
    /// The same for the whole answer, or the model app would read everything again.
    spec: ToolSpec,
    available: Vec<&'static str>,
}

/// Those tools the chat used before are there at once, because it most likely goes on with them. The others wait.
/// All of them can be asked for, because with little memory even those may have to go, see `core/src/chat/fit.rs`.
pub(crate) fn waiting(kits: Vec<Kit>, used: &HashSet<String>) -> Tools {
    let waiting: Vec<Kit> = kits.into_iter().filter(|k| !k.tools.is_empty()).collect();
    let is_known = |k: &&Kit| k.tools.iter().any(|t| used.contains(t.spec().name));
    let mut out: Tools = waiting.iter().filter(is_known).flat_map(|k| k.tools.clone()).collect();
    if !waiting.is_empty() {
        let names: Vec<&str> = waiting.iter().map(|k| k.name).collect();
        let lines: String = waiting.iter().map(|k| {
            let names: Vec<_> = k.tools.iter().map(|t| t.spec().name).collect();
            format!("\n- {}: {} ({})", k.name, k.about, names.join(", "))
        }).collect();
        let spec = ToolSpec {
            name: MORE,
            about: format!("Lets you discover more tools when useful for the request. Request a group before using a tool that is not already offered:{lines}"),
            inputs: json!({ "type": "object", "properties": { "for": { "type": "string", "enum": names } }, "required": ["for"] }),
        };
        let all = waiting.iter().filter(|k| !is_known(k)).flat_map(|k| k.tools.clone()).collect();
        let available = std::iter::once(MORE).chain(waiting.iter().flat_map(|k| k.tools.iter().map(|t| t.spec().name))).collect();
        out.push(Arc::new(More { now: Mutex::new(Kits { waiting, fresh: vec![] }), all, spec, available }));
    }
    out
}

impl More {
    fn now(&self) -> MutexGuard<'_, Kits> {
        self.now.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Takes out the first kit that fits.
    fn take(&self, fits: impl Fn(&Kit) -> bool) -> Option<(String, String)> {
        let mut now = self.now();
        let at = now.waiting.iter().position(fits)?;
        let kit = now.waiting.remove(at);
        let names: Vec<&str> = kit.tools.iter().map(|t| t.spec().name).collect();
        let hints: Vec<String> = kit.tools.iter().map(|t| t.hint()).filter(|h| !h.is_empty()).collect();
        now.fresh.extend(kit.tools.iter().cloned());
        Some((names.join(", "), hints.join("\n\n")))
    }
}

#[async_trait]
impl Tool for More {
    fn spec(&self) -> ToolSpec {
        self.spec.clone()
    }

    fn available_names(&self) -> Vec<&'static str> {
        self.available.clone()
    }

    fn deed(&self) -> Deed {
        Deed::Looked
    }

    fn starting(&self, inputs: &Value) -> Value {
        json!({ "for": inputs["for"] })
    }

    async fn run(&self, inputs: Value, _: &At<'_>) -> Outcome {
        let shown = self.starting(&inputs);
        let wanted = inputs["for"].as_str().unwrap_or("").trim().to_lowercase();
        match self.take(|k| k.name == wanted) {
            Some((names, hints)) => Outcome::done(format!("You have these tools now: {names}. Go on with them.\n\n{hints}").trim_end().to_string(), shown).later(format!("The tools {names} were there.")),
            None => {
                let known: Vec<&str> = self.now().waiting.iter().map(|k| k.name).collect();
                let left = if known.is_empty() { "You have all tools now.".into() } else { format!("There are more tools for: {}.", known.join(", ")) };
                Outcome::failed(left, shown)
            }
        }
    }

    fn brings(&self) -> Tools {
        std::mem::take(&mut self.now().fresh)
    }

    /// A model that knows a tool from earlier in the chat calls it by its name.
    fn called(&self, name: &str) {
        self.take(|k| k.tools.iter().any(|t| t.spec().name == name));
    }

    async fn ended(&self, message_id: &str) {
        for t in &self.all {
            t.ended(message_id).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::Calculate;

    fn kits() -> Vec<Kit> {
        vec![Kit { name: "sums", about: "numbers", tools: vec![Arc::new(Calculate)] }, Kit { name: "none", about: "nothing", tools: vec![] }]
    }

    fn names(tools: &Tools) -> Vec<&'static str> {
        tools.iter().map(|t| t.spec().name).collect()
    }

    #[test]
    fn tools_wait_until_they_are_asked_for_or_were_used_before() {
        let tools = waiting(kits(), &HashSet::new());
        assert_eq!(names(&tools), [MORE]);
        assert!(tools[0].spec().about.ends_with("\n- sums: numbers (calculate)"), "an empty kit is not offered");
        assert_eq!(tools[0].available_names(), [MORE, super::super::CALCULATE]);
        assert!(tools[0].brings().is_empty());
        tools[0].called("read_file");
        assert!(tools[0].brings().is_empty());
        tools[0].called(super::super::CALCULATE);
        assert_eq!(names(&tools[0].brings()), [super::super::CALCULATE]);
        assert!(tools[0].brings().is_empty(), "only once");
        assert_eq!(names(&waiting(kits(), &HashSet::from([super::super::CALCULATE.to_string()]))), [super::super::CALCULATE, MORE]);
        assert!(waiting(vec![], &HashSet::new()).is_empty());
    }
}
