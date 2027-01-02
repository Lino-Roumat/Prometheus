//! Saved counts and timings. Missing provider measurements stay missing.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timing: Option<UsageTiming>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit_nanos: Option<u64>,
    pub input: u64,
    pub output: u64,
    /// How full the model's memory was in the last round.
    pub context: u64,
    pub limit: Option<u64>,
    /// Tokens per second while it wrote. Loading, reading, tools and waiting for the person don't count.
    pub speed: Option<f64>,
    /// The model app did not say how much it read, so Prometheus estimated it. The same for what it wrote.
    pub input_guessed: bool,
    pub output_guessed: bool,
}

/// Timings for the main answer rounds, not title, memory or other auxiliary requests.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct UsageTiming {
    /// Time spent preparing the prompt and finding tools, excluding the model app.
    pub preparation_ms: Option<u64>,
    /// Time preparing the model app, excluding waiting for its turn.
    pub provider_prepare_ms: Option<u64>,
    /// Wall time from the first counted request to its first visible text, thought or tool call.
    /// Includes transport, prefill, and any unstreamed reasoning; not an estimate of prefill.
    pub first_output_ms: Option<u64>,
    /// Provider-reported totals, only when every counted round reported the measurement.
    pub prompt_ms: Option<u64>,
    pub generation_ms: Option<u64>,
    pub load_ms: Option<u64>,
    pub evaluated_tokens: Option<u64>,
    pub cached_tokens: Option<u64>,
    pub rounds: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn old_usage_survives_without_inventing_timings() {
        let old = json!({"input":12,"output":3,"context":15,"limit":1024,"speed":5.0,"inputGuessed":false,"outputGuessed":false});
        let usage: Usage = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(usage.timing, None);
        assert_eq!(serde_json::to_value(usage).unwrap(), old);
    }
}
