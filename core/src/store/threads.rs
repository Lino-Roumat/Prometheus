//! What the chats of a project are to each other: the jobs that chats gave to threads, and chats that were branched
//! off from others.

use super::{chats, messages, new_id, now, search, skills, Chat, Message, State, Store};
use crate::problem::{Problem, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

/// Who wrote a question, when it was not the person: a chat for one of its threads, or Prometheus when it brings
/// results to the chat that gave the jobs, or a model that began a chat because the person asked for it, or when the
/// person answered questions that outlived their answer. A thread can ask the chat above it for a decision, and that
/// one replies. Both have the words in their body, and in `brings` the answers they come from.
pub const JOB: &str = "job";
pub const RESULTS: &str = "results";
pub const ASKED: &str = "asked";
pub const ANSWERS: &str = "answers";
pub const QUESTIONS: &str = "questions";
pub const REPLY: &str = "reply";

/// A thread that comes back with a question to the chat that gave it a job. What it found stays in the thread.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Brought {
    pub thread: String,
    pub name: String,
    /// Its result. None when it did not finish.
    pub answer: Option<String>,
}

/// The results in `brings` went to this chat. Those that did not finish may still come.
pub(super) fn set_brought(db: &Connection, giver: &str, brings: &[Brought]) -> Result<()> {
    for b in brings.iter().filter(|b| b.answer.is_some()) {
        db.execute("UPDATE jobs SET brought = 1 WHERE main_id = ?1 AND thread_id = ?2", params![giver, b.thread])?;
    }
    Ok(())
}

/// The chat that gave this job. A branch has a copy of the question.
pub(super) fn given_by(db: &Connection, question: &str) -> Result<Option<String>> {
    let sql = "SELECT main_id FROM jobs WHERE question = (SELECT coalesce(copy_of, id) FROM messages WHERE id = ?1)";
    Ok(db.prepare_cached(sql)?.query_row([question], |r| r.get(0)).optional()?)
}

impl Store {
    /// The other chats of a project, the first one made first. Those that were put away are not among them, and neither
    /// are those that a local model wrote in when it is for a model online.
    pub fn conversations(&self, project: &str, but: &str, online: bool) -> Result<Vec<Chat>> {
        let db = self.db();
        let mut q = db.prepare(&format!("SELECT {} FROM chats WHERE project_id = ?1 AND archived = 0 AND id <> ?2
             AND NOT (?3 AND EXISTS (SELECT 1 FROM messages WHERE chat_id = chats.id AND place = 'local')) ORDER BY created_at, id", chats::COLUMNS))?;
        let all = q.query_map(params![project, but, online], chats::read)?.collect::<rusqlite::Result<_>>()?;
        Ok(all)
    }

    /// The thread gets this job and works on it in `answer`. When it has nothing else in it, it began with that.
    pub fn add_job(&self, giver: &str, thread: &str, answer: &str) -> Result<()> {
        self.db().execute(
            "INSERT INTO jobs (id, main_id, thread_id, created_at, question, began)
             SELECT ?1, ?2, ?3, ?4, q.id, q.parent_id IS NULL FROM messages a JOIN messages q ON q.id = a.parent_id WHERE a.id = ?5",
            params![new_id(), giver, thread, now(), answer],
        )?;
        Ok(())
    }

    /// The threads that got a job from this chat, in the order of their last one. With `open` only those whose
    /// results it still waits for.
    pub fn given(&self, giver: &str, open: bool) -> Result<Vec<Chat>> {
        let db = self.db();
        let mut q = db.prepare(&format!(
            "SELECT {} FROM chats WHERE id IN (SELECT thread_id FROM jobs WHERE main_id = ?1 AND NOT (?2 AND brought)) ORDER BY (SELECT max(rowid) FROM jobs WHERE thread_id = chats.id)",
            chats::COLUMNS
        ))?;
        let all = q.query_map(params![giver, open], chats::read)?.collect::<rusqlite::Result<_>>()?;
        Ok(all)
    }

    /// The chats that wait for this thread.
    pub fn givers(&self, thread: &str) -> Result<Vec<String>> {
        let db = self.db();
        let mut q = db.prepare_cached("SELECT DISTINCT main_id FROM jobs WHERE thread_id = ?1 AND brought = 0")?;
        let all = q.query_map([thread], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        Ok(all)
    }

    /// The chat that gave this thread the job it is on.
    pub fn giver(&self, thread: &str) -> Result<Option<Chat>> {
        let sql = format!("SELECT {} FROM chats WHERE id = (SELECT main_id FROM jobs WHERE thread_id = ?1 AND brought = 0 ORDER BY rowid DESC LIMIT 1)", chats::COLUMNS);
        Ok(self.db().query_row(&sql, [thread], chats::read).optional()?)
    }

    /// What this answer is for, looking past what was decided on the way: by the person with a click, or by the chat
    /// above that it had asked.
    pub fn task_of(&self, answer: &str) -> Result<Option<Message>> {
        let db = self.db();
        let mut from = messages::load(&db, answer)?.parent_id;
        while let Some(id) = from {
            let q = messages::load(&db, &id)?;
            if ![Some(ANSWERS), Some(REPLY)].contains(&q.written_by.as_deref()) {
                return Ok(Some(q));
            }
            from = q.parent_id.map(|a| messages::load(&db, &a)).transpose()?.and_then(|a| a.parent_id);
        }
        Ok(None)
    }

    /// Every thread below this chat with a job that is not done with.
    pub fn below(&self, giver: &str) -> Result<Vec<String>> {
        let db = self.db();
        let mut q = db.prepare_cached(
            "WITH RECURSIVE below (thread) AS (
               SELECT thread_id FROM jobs WHERE main_id = ?1 AND brought = 0
               UNION SELECT j.thread_id FROM jobs j JOIN below ON j.main_id = below.thread WHERE j.brought = 0)
             SELECT thread FROM below",
        )?;
        let all = q.query_map([giver], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        Ok(all)
    }

    /// How many chats wait for this one, each for the next.
    pub fn depth(&self, thread: &str) -> Result<usize> {
        let sql = "WITH RECURSIVE up (id, n) AS (
                     SELECT ?1, 0
                     UNION SELECT j.main_id, n + 1 FROM up JOIN jobs j ON j.thread_id = up.id WHERE j.brought = 0 AND n < 20)
                   SELECT max(n) FROM up";
        Ok(self.db().query_row(sql, [thread], |r| r.get::<_, i64>(0))? as usize)
    }

    /// Nobody waits for this thread any more, and what it gave out goes to the chat it had its own job from.
    pub(super) fn forget_jobs(tx: &Connection, thread: &str) -> Result<()> {
        let parent: Option<String> = tx.query_row("SELECT main_id FROM jobs WHERE thread_id = ?1 AND began = 1", [thread], |r| r.get(0)).optional()?;
        tx.execute("DELETE FROM jobs WHERE thread_id = ?1", [thread])?;
        if let Some(parent) = parent {
            tx.execute("UPDATE jobs SET main_id = ?2 WHERE main_id = ?1", [thread, &parent])?;
            // it may have given that one something to do as well, and no chat waits for itself
            tx.execute("DELETE FROM jobs WHERE main_id = thread_id", [])?;
            tx.execute(
                "UPDATE jobs SET brought = 1 WHERE main_id = ?1 AND brought = 0 AND ?1 IN (
                   WITH RECURSIVE below (thread) AS (
                     SELECT j.thread_id FROM jobs j WHERE j.main_id = jobs.thread_id AND j.brought = 0
                     UNION SELECT j.thread_id FROM jobs j JOIN below ON j.main_id = below.thread WHERE j.brought = 0)
                   SELECT thread FROM below)",
                [&parent],
            )?;
        }
        Ok(())
    }

    /// The last message of the version of a chat on screen.
    pub fn last_message(&self, chat: &str) -> Result<Option<Message>> {
        let db = self.db();
        let head: Option<String> = db.query_row("SELECT head FROM chats WHERE id = ?1", [chat], |r| r.get(0))?;
        head.map(|id| messages::load(&db, &id)).transpose()
    }

    /// What the person asked last in a chat, when that was after this moment.
    pub fn last_asked(&self, chat: &str, since: i64) -> Result<Option<String>> {
        let sql = "SELECT body FROM messages WHERE chat_id = ?1 AND role = 'user' AND (written_by IS NULL OR written_by = ?3) AND created_at > ?2 AND body <> '' ORDER BY created_at DESC, rowid DESC LIMIT 1";
        Ok(self.db().query_row(sql, params![chat, since, ASKED], |r| r.get(0)).optional()?)
    }

    /// The place among all jobs when this answer is work that a chat gave: a higher number was given later. What
    /// the thread writes once its own threads are back, or once something was decided, still belongs to its job. None when the person asked.
    pub fn job_number(&self, answer: &str) -> Result<Option<i64>> {
        let sql = "WITH RECURSIVE up (id, by) AS (
                     SELECT q.id, q.written_by FROM messages a JOIN messages q ON q.id = a.parent_id WHERE a.id = ?1
                     UNION ALL SELECT q.id, q.written_by FROM up JOIN messages here ON here.id = up.id JOIN messages a ON a.id = here.parent_id
                       JOIN messages q ON q.id = a.parent_id WHERE up.by IN (?3, ?4, ?5))
                   SELECT m.rowid FROM up JOIN messages m ON m.id = up.id WHERE up.by = ?2";
        Ok(self.db().query_row(sql, [answer, JOB, RESULTS, QUESTIONS, REPLY], |r| r.get(0)).optional()?)
    }

    /// A branch of a branch may still point to the first chat, even after its parent is gone.
    pub(crate) fn export_copies(&self) -> Result<std::collections::BTreeMap<String, String>> {
        let db = self.db();
        let mut q = db.prepare("SELECT id, copy_of FROM messages WHERE copy_of IS NOT NULL")?;
        let rows = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    /// A new chat with everything up to this answer. The chat it comes from stays as it is.
    pub fn branch(&self, answer: &str) -> Result<String> {
        let mut db = self.db();
        let tx = db.transaction()?;
        let last = messages::load(&tx, answer)?;
        if last.role != "assistant" || matches!(last.state, State::Waiting | State::Running) {
            return Err(Problem::new("bad_request"));
        }
        let chat = new_id();
        tx.execute(
            "INSERT INTO chats (id, title, model, effort, created_at, updated_at, project_id, web, branch_of)
             SELECT ?1, title, model, effort, ?3, ?3, project_id, web, id FROM chats WHERE id = ?2",
            params![chat, last.chat_id, now()],
        )?;
        let title: String = tx.query_row("SELECT title FROM chats WHERE id = ?1", [&chat], |r| r.get(0))?;
        search::insert_title(&tx, &chat, &title)?;
        let path: Vec<String> = tx
            .prepare(
                "WITH RECURSIVE up (id, parent_id, depth) AS (
                   SELECT id, parent_id, 0 FROM messages WHERE id = ?1
                   UNION ALL SELECT m.id, m.parent_id, depth + 1 FROM messages m JOIN up ON m.id = up.parent_id)
                 SELECT id FROM up ORDER BY depth DESC",
            )?
            .query_map([answer], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        let mut parent: Option<String> = None;
        for old in path {
            let id = new_id();
            // what was remembered and what was changed in the project belong to the answer that did it
            tx.execute(
                "INSERT INTO messages (id, chat_id, parent_id, role, body, thinking, state, problem, model, model_name, place, thinking_ms, total_ms, left_out,
                   created_at, files_left, learned, facts_left, usage, copy_of, written_by, brings, said, without, allows, found, thought_times)
                 SELECT ?1, ?2, ?3, role, body, thinking, state, problem, model, model_name, place, thinking_ms, total_ms, left_out,
                   created_at, files_left, 1, facts_left, usage, coalesce(copy_of, id), written_by, brings, said, without, allows, found, thought_times FROM messages WHERE id = ?4",
                params![id, chat, parent, old],
            )?;
            tx.execute("INSERT INTO message_files (message_id, file_id, position) SELECT ?1, file_id, position FROM message_files WHERE message_id = ?2", params![id, old])?;
            skills::copy_use(&tx, &old, &id)?;
            tx.execute(
                "INSERT INTO steps (id, message_id, position, round, tool, inputs, state, shown, result, body_at, thinking_at, total_ms)
                 SELECT lower(hex(randomblob(16))), ?1, position, round, tool, inputs, state, shown, result, body_at, thinking_at, total_ms FROM steps WHERE message_id = ?2",
                params![id, old],
            )?;
            tx.execute("INSERT INTO shots (id, message_id, data) SELECT id, ?1, data FROM shots WHERE message_id = ?2", params![id, old])?;
            // These IDs are new. Deleting a previous entry would scan the whole index for each copy.
            search::insert_message(&tx, &id)?;
            parent = Some(id);
        }
        tx.execute("UPDATE chats SET head = ?2 WHERE id = ?1", params![chat, parent])?;
        tx.commit()?;
        Ok(chat)
    }

    /// A branch goes by the name of its chat until something is asked in it.
    pub fn name_branch(&self, chat: &str, title: &str) -> Result<()> {
        let fresh: bool = self.db().query_row(
            "SELECT named = 0 AND EXISTS (SELECT 1 FROM messages WHERE id = chats.head AND copy_of IS NOT NULL) FROM chats WHERE id = ?1",
            [chat],
            |r| r.get(0),
        )?;
        if fresh {
            self.suggest_title(chat, title)?;
        }
        Ok(())
    }
}
