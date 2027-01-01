//! What a phone may ask of the PC: everything its screens need, by name. What is not here is refused, so something
//! new in the core stays on the PC until it is added. `src/phone/allowed.test.ts` compares this with the screens.

use serde_json::Value;

const ALLOWED: [&str; 89] = [
    // conversations and answers
    "start", "chats", "chat", "search", "change_chat", "delete_chat", "ask", "ready", "again", "branch", "stop", "stop_threads", "resume_threads", "allow_changes",
    "reply", "answer_card", "undo_step", "bring_back", "delete_message", "undo_changes", "see_change", "link_chat", "link_creation",
    // projects and files
    "save_project", "delete_project", "forget_folder", "add_project_file", "change_file", "remove_project_file", "add_file", "add_zip_piece", "zip_files",
    "file_words", "picture", "shot", "apps", "phone_app", "close_app",
    // memory
    "memories", "write_fact", "delete_facts", "undo_delete", "unlearn",
    // creations
    "creations", "creations_found", "creation_pages", "creation_keep", "creation_kept", "creation_mark", "creation_tried", "page_tried",
    // skills
    "skill", "skill_shelf", "look_for_skills", "found_skill", "get_skills", "newer_skill", "write_skill", "change_skill", "delete_skill", "drop_skill_draft",
    // models, services and settings
    "sources", "open_app", "free_app", "unlock_app", "connect", "offered", "choose_model", "disconnect", "favourite", "set", "web", "copies",
    "check_update", "seen_update", "install_update",
    // GitHub
    "github", "connect_github", "wait_github", "cancel_github", "disconnect_github", "github_repos", "create_repo", "look_new_repo", "link_repo",
    "latest_repo", "leave_repo", "repo_state", "stop_download",
];

pub fn allowed(name: &str, args: &Value) -> bool {
    // a phone keeps its own drafts, and can't say that those of the PC are saved
    ALLOWED.contains(&name) && !(name == "ask" && args.get("desktopDraft").is_some()) && !(name == "set" && args["key"] == "back")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn private_edits_do_not_notify_a_phone() {
        for name in ["save_drafts", "recover_drafts", "repo_request"] {
            assert!(!super::super::changes(name));
        }
        assert!(super::super::changes("ask"));
    }

    #[test]
    fn only_what_the_screens_of_a_phone_need_is_answered() {
        assert!(allowed("chats", &json!({})) && allowed("set", &json!({ "key": "theme" })));
        for (name, args) in [("save_drafts", json!({})), ("ask", json!({"desktopDraft":"new"})), ("repo_request", json!({})), ("recover_drafts", json!({})), ("something_new", json!({})), ("change_plan", json!({"id":"plan","points":["a map"]})), ("set", json!({ "key": "back" }))] {
            assert!(!allowed(name, &args), "{name}");
        }
    }
}
