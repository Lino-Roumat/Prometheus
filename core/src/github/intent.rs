//! Read-only repository audit guidance.

use regex::Regex;
use std::sync::LazyLock;

pub fn audit(question: &str) -> bool {
    static AUDIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)\b(audit|auditer|audite|inspect|review|analyse|analyze|examine|inspecte)\b"
    ).unwrap());
    static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)\b(repos?|repository|codebase|dépôt|depot|project|projet)\b"
    ).unwrap());
    AUDIT.is_match(question) && CODE.is_match(question)
}

pub const GUIDE: &str = "For a repository audit, inspect the linked folder with list_files, then read_file on relevant source and tests. Follow imports. Use find_text and continue long reads from the indicated line. GitHub metadata alone is not a code review. Cite paths, distinguish checked from unexamined areas, and flag checks you did not run. Do not edit or send anything for a read-only audit.";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recognize_requests_without_matching_parts_of_other_words() {
        assert!(audit("Give this repo a full audit"));
        assert!(audit("Analyse ce projet"));
        assert!(!audit("Review PR #3"));
        assert!(!audit("Update the repository"));
    }
}
