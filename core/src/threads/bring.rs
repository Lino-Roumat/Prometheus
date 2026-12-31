//! Results on their way back to the chat that gave the jobs. It hears of them once nothing it gave out is still
//! being worked on, or with the next thing the person asks there, whichever comes first.

use crate::chat::Answers;
use crate::events::Event;
use crate::problem::Result;
use crate::store::{Brought, Chat, Gone, NewAnswer, NewQuestion, State, JOB, QUESTIONS, RESULTS};
use std::collections::HashSet;

/// For a thread that was cut off after it changed files. Another answer in the place of that one would take away the
/// only way back.
const GO_ON: &str = "You were stopped before you were done. What you changed in the files so far is still there. Look at how far you got, and finish the job.";

impl Answers {
    /// More is to come of its last answer: it is being written, or it waits for threads of its own or for a decision. The same while
    /// it is being deleted, so that nobody hears of a thread that is gone a moment later.
    pub(crate) fn unsettled(&self, c: &Chat) -> bool {
        c.waits || c.asks || self.busy(&c.id) || self.leaving.lock().unwrap().contains(&c.id)
    }

    /// The finished threads this chat has not heard of. With `all`, nothing before every one has ended, and
    /// then also the ones that did not finish.
    pub(crate) fn brings(&self, giver: &str, all: bool) -> Result<Vec<Brought>> {
        let jobs = self.store.given(giver, true)?;
        if all && jobs.iter().any(|c| self.unsettled(c)) {
            return Ok(vec![]);
        }
        let mut out = vec![];
        for c in jobs {
            let done = c.last == Some(State::Done) && !self.unsettled(&c);
            if done || all {
                let answer = if done { self.store.last_message(&c.id)?.map(|m| m.id) } else { None };
                out.push(Brought { thread: c.id, name: c.title, answer });
            }
        }
        Ok(out)
    }

    /// An answer ended in this chat. When that was the last one another chat waited for, it goes on there.
    pub(crate) fn share(&self, chat: &str) {
        match self.try_share(chat) {
            // it was deleted meanwhile
            Err(p) if p.code == "not_found" => {}
            Err(problem) => (self.tell)(Event::Problem { problem }),
            Ok(()) => {}
        }
    }

    fn try_share(&self, chat: &str) -> Result<()> {
        // whoever pressed Stop or closes Prometheus wants quiet: what is there comes with their next question
        let c = self.store.chat(chat)?;
        if matches!(c.last, Some(State::Stopped | State::Interrupted)) {
            return Ok(());
        }
        self.hand_down(&c)?;
        if self.go_on(chat)? {
            return Ok(());
        }
        let mut next = vec![chat.to_string()];
        while let Some(chat) = next.pop() {
            // its threads are still at work, so this was not its last word
            let c = self.store.chat(&chat)?;
            if !c.asks && self.unsettled(&c) {
                continue;
            }
            for giver in self.store.givers(&chat)? {
                // one that hears nothing new may itself be what another one waits for
                if !self.go_on(&giver)? {
                    next.push(giver);
                }
            }
        }
        Ok(())
    }

    /// Lets a chat go on with what its threads ask or found. False when there is nothing for it to do.
    fn go_on(&self, giver: &str) -> Result<bool> {
        let _one = self.one.lock().unwrap_or_else(|e| e.into_inner());
        if self.busy(giver) {
            // it is looked at again when that answer ends
            return Ok(true);
        }
        if self.decide(giver, false)? {
            return Ok(true);
        }
        let brings = self.brings(giver, true)?;
        let c = self.store.chat(giver)?;
        if c.asks {
            // first it needs an answer itself
            return Ok(false);
        }
        // The person sees what failed and can go on with it. A thread with a job of its own has to say so itself.
        let worth = brings.iter().any(|b| b.answer.is_some()) || !brings.is_empty() && c.waits && self.failed(&brings)? && !self.store.givers(giver)?.is_empty();
        let model = c.model.as_deref().and_then(|m| self.hub.model(m).ok());
        let (true, Some(model)) = (worth, model) else { return Ok(false) };
        let new = NewAnswer { model: &model, effort: &c.effort, web: c.web };
        let id = self.store.ask(giver, &NewQuestion { written_by: Some(RESULTS), brings: &brings, ..NewQuestion::default() }, &new)?;
        self.begin(c.id.clone(), id, model, c.effort);
        (self.tell)(Event::Begun { chat_id: c.id });
        Ok(true)
    }

    /// Messages of a chat are gone, and other chats had something to do with them.
    pub(crate) fn let_go(&self, gone: Gone) {
        for t in &gone.threads {
            self.stop(t);
            if let Err(problem) = self.stop_jobs(t) {
                (self.tell)(Event::Problem { problem });
            }
        }
        self.toolbox.agent.zips.tidy(&self.store);
        gone.givers.iter().for_each(|g| self.share(g));
    }

    /// Deletes a chat, once its answer has ended.
    pub(crate) async fn delete_chat(&self, id: &str) -> Result<()> {
        self.remove_chat(id, None).await
    }

    pub(crate) async fn remove_chat(&self, id: &str, original: Option<&crate::store::ChatChange>) -> Result<()> {
        if let Some(expected) = original {
            self.store.check_undo(id, expected)?;
        }
        let waited = self.store.givers(id)?;
        let folder = self.store.chat(id)?.folder;
        self.leaving.lock().unwrap().insert(id.to_string());
        self.stop_and_wait(id).await;
        let gone = self.store.delete_chat(id, original);
        self.leaving.lock().unwrap().remove(id);
        gone?;
        self.toolbox.agent.zips.tidy(&self.store);
        // the folder stays on the PC, with everything in it
        self.toolbox.agent.left(folder)?;
        // it may have been the last one another chat waited for
        waited.iter().for_each(|m| self.share(m));
        Ok(())
    }

    /// Deletes a project with everything in it, once the answers in its chats have ended.
    pub(crate) async fn delete_project(&self, id: &str) -> Result<()> {
        let folder = self.store.project(id)?.folder;
        let built = self.store.folders_in(id)?;
        let mut leaving = HashSet::new();
        let gone = self.empty_project(id, &mut leaving).await;
        self.leaving.lock().unwrap().retain(|c| !leaving.contains(c));
        let waited = gone?;
        self.toolbox.agent.deleted(id, folder).await?;
        built.into_iter().try_for_each(|f| self.toolbox.agent.left(Some(f)))?;
        // chats elsewhere may have waited for one that was in it
        waited.iter().for_each(|m| self.share(m));
        Ok(())
    }

    /// Gives back the chats outside of it that waited for one inside.
    async fn empty_project(&self, id: &str, leaving: &mut HashSet<String>) -> Result<Vec<String>> {
        loop {
            let chats = self.store.chats_of(id)?;
            leaving.extend(chats.iter().cloned());
            self.leaving.lock().unwrap().extend(chats.iter().cloned());
            // all of them first, or one that waits for its turn would begin when another stops
            chats.iter().for_each(|c| self.stop(c));
            for c in &chats {
                self.stop_and_wait(c).await;
            }
            // no answer begins while this is held
            let _one = self.one.lock().unwrap_or_else(|e| e.into_inner());
            // on a phone, the person may have gone on in it meanwhile
            if chats.iter().any(|c| self.busy(c)) {
                continue;
            }
            let mut waited = HashSet::new();
            for c in &chats {
                waited.extend(self.store.givers(c)?);
            }
            match self.store.delete_project(id, &chats) {
                // a chat came in or left
                Err(p) if p.code == "undo_late" => continue,
                gone => gone?,
            }
            return Ok(waited.into_iter().filter(|c| !chats.contains(c)).collect());
        }
    }

    /// None of them was stopped by the person.
    fn failed(&self, brings: &[Brought]) -> Result<bool> {
        for b in brings {
            if self.store.chat(&b.thread)?.last != Some(State::Failed) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Stops everything this chat gave out, and what came of that.
    pub(crate) fn stop_jobs(&self, giver: &str) -> Result<()> {
        self.store.below(giver)?.iter().for_each(|t| self.stop(t));
        // it may be about to decide something for one of them
        let last = self.store.last_message(giver)?.filter(|_| self.busy(giver));
        if last.map(|m| self.store.task_of(&m.id)).transpose()?.flatten().is_some_and(|q| q.written_by.as_deref() == Some(QUESTIONS)) {
            self.stop(giver);
        }
        Ok(())
    }

    /// Goes on with the jobs that were stopped, failed, or were cut off when Prometheus closed.
    pub(crate) fn resume_jobs(&self, giver: &str) -> Result<()> {
        let _one = self.one.lock().unwrap_or_else(|e| e.into_inner());
        let mut next = self.store.given(giver, true)?;
        if !self.busy(giver) {
            self.decide(giver, true)?;
        }
        while !next.is_empty() {
            let c = next.remove(0);
            if self.busy(&c.id) {
                continue;
            }
            if c.waits {
                // it goes on by itself once its own threads are done
                next.extend(self.store.given(&c.id, true)?);
                self.decide(&c.id, true)?;
                continue;
            }
            let (false, Some(last), Some(model)) = (c.last == Some(State::Done), self.store.last_message(&c.id)?, &c.model) else { continue };
            let model = self.hub.model(model)?;
            let new = NewAnswer { model: &model, effort: &c.effort, web: c.web };
            let id = match &last.changes {
                Some(changes) if changes["state"] != "undone" => self.store.ask(&c.id, &NewQuestion { body: GO_ON, written_by: Some(JOB), ..NewQuestion::default() }, &new)?,
                _ => self.store.answer_again(&last.id, &new)?,
            };
            self.begin(c.id.clone(), id, model, c.effort);
            (self.tell)(Event::Begun { chat_id: c.id });
        }
        Ok(())
    }
}
