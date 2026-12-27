//! Keep the list of temporary files in the private task record, outside the project.
use super::{Problem, Result, State, Undo};
use crate::skills::programs::Bundle;

impl Undo {
    pub(crate) fn stage(&self, id: &str, bundles: &[Bundle]) -> Result<()> {
        let running = self.lock();
        let (home, mut task) = self.find(id)?;
        if !running.contains(id) || task.state != State::Running || task.id != id {
            return Err(Problem::new("stopped"));
        }
        let result = task.staged.place(&task.project, bundles);
        // Even a failed setup may have written some files. Never start a command
        // until recovery knows what we created.
        home.record(&task)?;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn sample() -> Bundle {
        Bundle { name: "pdf".into(), files: vec![
            ("scripts/read.py".into(), b"original".to_vec()),
            ("SKILL.md".into(), b"help".to_vec()),
        ] }
    }

    #[test]
    fn restart_cleans_only_recorded_unchanged_files_even_after_a_retry() {
        let project = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let undo = Undo::new(data.path().into());
        let task = undo.begin(project.path()).unwrap().task;
        undo.stage(&task, &[sample()]).unwrap();
        let all = project.path().join(".skills");
        let file = all.join("pdf/scripts/read.py");
        fs::write(&file, "modified").unwrap();
        fs::write(all.join("pdf/extra.txt"), "added").unwrap();
        assert!(undo.stage(&task, &[sample()]).is_err());
        drop(undo);

        let reopened = Undo::new(data.path().into());
        let result = reopened.finish(&task).unwrap();
        assert!(result.cut_short);
        assert_eq!(fs::read_to_string(file).unwrap(), "modified");
        assert_eq!(fs::read_to_string(all.join("pdf/extra.txt")).unwrap(), "added");
        assert!(!all.join("pdf/SKILL.md").exists());
        assert_eq!(result.changes.len(), 2);
    }

    #[test]
    fn a_preexisting_folder_with_a_copied_marker_is_never_claimed() {
        let project = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let undo = Undo::new(data.path().into());
        let all = project.path().join(".skills");
        fs::create_dir(&all).unwrap();
        let marker = all.join(".gitignore");
        for text in ["# Temporary skill files for Prometheus\n*\n", "# Prometheus puts skills here while it works, and takes them away again\n*\n", "mine"] {
            fs::write(&marker, text).unwrap();
            let task = undo.begin(project.path()).unwrap().task;
            assert!(undo.stage(&task, &[sample()]).is_err());
            assert!(undo.finish(&task).unwrap().changes.is_empty());
            assert_eq!(fs::read_to_string(&marker).unwrap(), text);
        }
    }

    #[cfg(unix)]
    #[test]
    fn replaced_script_directories_are_never_followed() {
        use std::os::unix::fs::symlink;
        let project = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let undo = Undo::new(data.path().into());
        let task = undo.begin(project.path()).unwrap().task;
        undo.stage(&task, &[sample()]).unwrap();
        let scripts = project.path().join(".skills/pdf/scripts");
        fs::rename(&scripts, project.path().join("moved")).unwrap();
        fs::write(other.path().join("read.py"), "original").unwrap();
        symlink(other.path(), &scripts).unwrap();
        assert!(undo.stage(&task, &[sample()]).is_err());
        undo.finish(&task).unwrap();
        assert!(scripts.is_symlink());
        assert_eq!(fs::read_to_string(other.path().join("read.py")).unwrap(), "original");
    }
}
