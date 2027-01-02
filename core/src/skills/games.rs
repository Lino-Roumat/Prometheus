use crate::models::Model;
use regex::Regex;
use std::sync::LazyLock;

/// Its name says that it is a small one. We tried 4B and 12B: neither writes a whole game without mistakes.
pub fn is_tiny(model: &Model) -> bool {
    static SIZE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:^|[^a-z0-9.])(\d+(?:\.\d+)?)b(?:[^a-z0-9]|$)").unwrap());
    const BILLIONS: f64 = 13.0;
    [&model.id, &model.name].into_iter().find_map(|n| SIZE.captures(n)).and_then(|c| c[1].parse::<f64>().ok()).is_some_and(|b| b < BILLIONS)
}
