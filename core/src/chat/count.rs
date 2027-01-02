//! What an answer took: how much was read and written, and how fast.

use super::draft::Round;
use super::fit::tokens;
use crate::store::Usage;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;
use crate::wire::Ended;

/// Adds up the rounds of one answer.
#[derive(Default)]
pub struct Count {
    all: Usage,
    counted: bool,
    /// What was written while the time was known, and that time. The speed comes from these two.
    timed: u64,
    ms: u64,
}

/// Measure app-side preparation without including the provider, tools executing, or queue time.
pub(super) fn preparing<T>(ms: &AtomicU64, work: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let done = work();
    ms.fetch_add(start.elapsed().as_millis() as u64, Ordering::Relaxed);
    done
}

fn length(words: &str) -> u64 {
    if words.is_empty() { 0 } else { (tokens(words) - 4).max(1) }
}

impl Count {
    /// `guess` says how much was read when the model app does not.
    pub fn add(&mut self, end: &Ended, wrote: &Round, limit: Option<u64>, guess: impl FnOnce() -> u64) -> Usage {
        let read = end.read.unwrap_or_else(guess);
        let written = end.written.unwrap_or_else(|| length(&wrote.text) + length(&wrote.thinking) + wrote.calls.iter().map(|c| length(&c.name) + length(&c.inputs)).sum::<u64>());
        if let Some(ms) = end.writing_ms {
            self.timed += written.saturating_sub(end.unseen);
            self.ms += ms;
        }
        let all = &mut self.all;
        all.credit_nanos = if self.counted {
            all.credit_nanos.zip(end.credit_nanos).and_then(|(a,b)| a.checked_add(b))
        } else { end.credit_nanos };
        let timing = all.timing.get_or_insert_default();
        let sum = |old: Option<u64>, new: Option<u64>| {
            if self.counted { old.zip(new).and_then(|(a, b)| a.checked_add(b)) } else { new }
        };
        if !self.counted { timing.first_output_ms = end.first_output_ms; }
        timing.prompt_ms = sum(timing.prompt_ms, end.timing.prompt_ms);
        timing.generation_ms = sum(timing.generation_ms, end.timing.generation_ms);
        timing.load_ms = sum(timing.load_ms, end.timing.load_ms);
        timing.evaluated_tokens = sum(timing.evaluated_tokens, end.timing.evaluated_tokens);
        timing.cached_tokens = sum(timing.cached_tokens, end.timing.cached_tokens);
        timing.rounds += 1;
        self.counted = true;
        all.input += read;
        all.output += written;
        all.context = read + written;
        all.limit = limit;
        all.input_guessed |= end.read.is_none();
        all.output_guessed |= end.written.is_none();
        all.speed = (self.timed > 0 && self.ms > 0).then_some(self.timed as f64 * 1000.0 / self.ms as f64);
        all.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_missing_round_makes_the_cost_unknown() {
        let mut c = Count::default();
        let wrote = Round { text: String::new(), thinking: String::new(), calls: vec![], sealed: vec![] };
        for (price, expected) in [(Some(12), Some(12)), (Some(23), Some(35)), (None, None), (Some(10), None)] {
            let usage = c.add(&Ended { credit_nanos: price, ..Ended::default() }, &wrote, None, || 0);
            assert_eq!(usage.credit_nanos, expected);
        }
    }

    #[test]
    fn measured_rounds_preserve_first_output_and_only_sum_complete_provider_metrics() {
        let mut c = Count::default();
        let wrote = Round { text: String::new(), thinking: String::new(), calls: vec![], sealed: vec![] };
        for ms in [50, 25] {
            c.add(&Ended { first_output_ms: Some(ms), timing: crate::wire::ProviderTiming {
                prompt_ms: Some(ms), generation_ms: Some(ms * 2), cached_tokens: Some(0), ..Default::default()
            }, ..Ended::default() }, &wrote, None, || 0);
        }
        let timing = c.all.timing.clone().unwrap();
        assert_eq!((timing.first_output_ms, timing.prompt_ms, timing.generation_ms, timing.cached_tokens, timing.evaluated_tokens, timing.rounds),
            (Some(50), Some(75), Some(150), Some(0), None, 2));
        let unknown = c.add(&Ended::default(), &wrote, None, || 0).timing.unwrap();
        assert_eq!((unknown.first_output_ms, unknown.prompt_ms, unknown.generation_ms, unknown.cached_tokens, unknown.rounds),
            (Some(50), None, None, None, 3));
    }

    #[test]
    fn rounds_are_added_up_and_only_writing_counts_for_the_speed() {
        let wrote = |text: &str| Round { text: text.into(), thinking: String::new(), calls: vec![], sealed: vec![] };
        let mut c = Count::default();
        c.add(&Ended { read: Some(1000), written: Some(100), writing_ms: Some(2000), ..Ended::default() }, &wrote("x"), Some(8192), || 0);
        // thinking that was only counted, never seen, is no part of the time either
        let all = c.add(&Ended { read: Some(1200), written: Some(400), unseen: 300, writing_ms: Some(3000), ..Ended::default() }, &wrote("x"), Some(8192), || 0);
        assert_eq!(all, Usage { timing: Some(crate::store::UsageTiming { rounds: 2, ..Default::default() }), credit_nanos: None, input: 2200, output: 500, context: 1600, limit: Some(8192), speed: Some(40.0), input_guessed: false, output_guessed: false });
        // a round whose time is not known leaves the speed as it was
        let all = c.add(&Ended::default(), &wrote("Seven letters"), None, || 50);
        assert_eq!((all.input, all.output, all.speed, all.input_guessed, all.output_guessed), (2250, 503, Some(40.0), true, true));
    }
}
