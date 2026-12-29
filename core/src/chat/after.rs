//! The small things a local model does after an answer: naming the chat, and looking for something to remember.

use super::job::Job;
use super::{learn, title};
use crate::events::Event;
use crate::models::Route;
use crate::problem::Result;
use crate::store::JOB;

impl Job {
    /// After the first answer, or the first one in a branch, the model is asked for a better name.
    pub async fn name(&self, route: &Route, key: Option<String>, body: &str) {
        let store = &self.all.store;
        let Ok(messages) = store.messages(&self.chat) else { return };
        // questions the person answered with a click only divide the first answer, and so does what its threads found:
        // while they waited for the model there was no time for a name
        let mut own = messages.iter().filter(|m| !m.copied);
        let mut later = own.clone().skip(1).filter(|m| m.role == "user");
        let (Some(question), Some(answer), true) = (own.next(), own.next_back(), later.all(|m| !m.is_from_person() && m.written_by.as_deref() != Some(JOB))) else { return };
        let named = store.chat(&self.chat).map_or(true, |c| c.named);
        let can_be_quick = self.model.efforts.is_empty() || self.model.efforts[0] == "off";
        if answer.id != self.answer || named || !can_be_quick {
            return;
        }
        if let Some(t) = title::suggest(route, key, self.model.effort("off"), &question.body, body).await {
            if let Ok(chat) = store.suggest_title(&self.chat, &t) {
                (self.all.tell)(Event::Chat { chat });
            }
        }
    }

    /// Looks for something worth remembering in what was asked. When a new question stops this, the next
    /// answer makes up for it.
    pub async fn learn(&self, route: &Route, key: Option<String>) {
        let store = &self.all.store;
        let learned = async {
            if !store.memory_on()? {
                return Ok(());
            }
            let mut asked = store.unlearned(&self.answer)?;
            let recent = asked.split_off(asked.len().saturating_sub(3));
            store.learn(&self.answer, &asked.into_iter().map(|(id, _)| id).collect::<Vec<_>>(), &[])?;
            let project = store.chat(&self.chat)?.project_id.map(|id| store.project(&id)).transpose()?;
            let look = learn::Lookout { route, key, effort: self.model.effort("off"), project: project.as_ref().map(|p| p.name.as_str()) };
            // one at a time, because small models mix up what stands in two questions
            for (id, words) in recent {
                // An interrupted direct request must never run silently on a later turn.
                if request(&words).is_some() {
                    store.learn(&self.answer, &[id], &[])?;
                    continue;
                }
                let known = store.facts_for(project.as_ref().map(|p| p.id.as_str()))?;
                let Some(lessons) = look.read(&words, known).await else { break };
                if store.learn(&self.answer, &[id], &lessons)? {
                    (self.all.tell)(Event::Memory { chat_id: self.chat.clone(), message_id: self.answer.clone() });
                }
            }
            Result::Ok(())
        };
        match learned.await {
            Ok(()) => {}
            // the chat was deleted meanwhile
            Err(p) if p.code == "not_found" => {}
            Err(problem) => (self.all.tell)(Event::Problem { problem }),
        }
    }
}

/// Standalone requests only. Leave questions, quoted instructions and other work to the chat.
pub(super) fn request(words: &str) -> Option<bool> {
    if words.len() > 1200 || words.contains(['?', '\n', '`']) {
        return None;
    }
    let lower = words.trim().to_lowercase();
    let command = lower.strip_prefix("please ").unwrap_or(&lower);
    if [" and then ", " and tell ", " and write ", " et puis ", " et dis "].iter().any(|s| command.contains(s)) {
        return None;
    }
    if ["forget that ", "forget my ", "forget: ", "forget about ", "oublie que ", "oublie mon ", "oublie ma "].iter().any(|s| command.starts_with(s)) {
        return Some(true);
    }
    ["remember that ", "remember my ", "remember: ", "remember this: ", "save to memory: ", "retiens que ", "souviens-toi que ", "mémorise "]
        .iter().any(|s| command.starts_with(s)).then_some(false)
}

impl Job {
    /// Use the same guarded local extractor, but wait for its transaction rather than
    /// streaming a guessed acknowledgement. No later automatic pass for this request.
    pub(super) async fn explicit(&self, q: &crate::store::Message, chat: &crate::store::Chat, forget: bool) -> Result<(&'static str, bool)> {
        use crate::store::Lesson;
        let store = &self.all.store;
        if !store.memory_on()? {
            return Ok(("Memory is off. Nothing was changed.", false));
        }
        let unchanged = ("No change confirmed. Check Memory in Settings.", false);
        if !store.unlearned(&self.answer)?.iter().any(|(id, _)| id == &q.id) {
            return Ok(unchanged);
        }
        let desk = self.sit_down().await?;
        let project = chat.project_id.as_deref().map(|id| store.project(id)).transpose()?;
        let look = learn::Lookout { route: &desk.route, key: desk.key, effort: self.model.effort("off"), project: project.as_ref().map(|p| p.name.as_str()) };
        let mut lessons = look.read(&q.body, store.facts_for(chat.project_id.as_deref())?).await.unwrap_or_default();
        lessons.retain(|l| matches!(l, Lesson::Forget { .. }) == forget);
        if store.chat(&self.chat)?.project_id != chat.project_id {
            lessons.clear();
        }
        if store.learn(&self.answer, std::slice::from_ref(&q.id), &lessons)? {
            Ok((if forget { "Removed from memory." } else { "Saved to memory." }, true))
        } else {
            Ok(unchanged)
        }
    }
}
