//! Make the GitHub tools available on the first turn when the question names them.
//! This only changes tool discovery. It never grants access or authorizes a write.

use regex::Regex;
use std::sync::LazyLock;

pub fn requested(question: &str) -> bool {
    static REPO: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)\b(github|repos?|repositor(?:y|ies)|pull[ -]requests?|prs?|dépôts?|depot|issues?\s*#\d+|ci checks)\b"
    ).unwrap());
    // Tool arguments and pasted JSON often contain repository names.
    REPO.is_match(question.split('{').next().unwrap_or_default())
}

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
        for q in ["Can you open PR #4?", "Audit this repository", "Audite ce dépôt", "What's on GitHub?", "list my repos"] {
            assert!(requested(q));
        }
        for q in ["Print a report", "prepare a reply", "Use: list_github {}"] {
            assert!(!requested(q));
        }
        assert!(audit("Give this repo a full audit"));
        assert!(audit("Analyse ce projet"));
        assert!(!audit("Review PR #3"));
        assert!(!audit("Update the repository"));
    }
}
