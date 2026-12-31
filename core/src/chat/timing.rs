//! Send a duration once its words have arrived. A round can be cancelled even while it thinks.
use super::draft::{held, Draft};
use super::job::Job;
use crate::events::Event;
use std::sync::Mutex;

pub(super) struct Timing<'a> {
    job: &'a Job,
    draft: &'a Mutex<Draft>,
    sent: usize,
}

impl<'a> Timing<'a> {
    pub fn new(job: &'a Job, draft: &'a Mutex<Draft>) -> Self {
        Self { job, draft, sent: held(draft).thought_times.len() }
    }

    pub fn publish(&mut self, ending: bool) {
        let times = {
            let mut d = held(self.draft);
            if ending {
                d.stop_thinking();
            }
            if self.sent == d.thought_times.len() {
                return;
            }
            self.sent = d.thought_times.len();
            d.thought_times.clone()
        };
        let job = self.job;
        if let Err(problem) = job.all.store.save_thought_times(&job.answer, &times) {
            (job.all.tell)(Event::Problem { problem });
        }
        (job.all.tell)(Event::Thoughts { chat_id: job.chat.clone(), message_id: job.answer.clone(), times });
    }
}

impl Drop for Timing<'_> {
    fn drop(&mut self) {
        self.publish(true);
    }
}
