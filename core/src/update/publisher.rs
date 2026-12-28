//! Windows signature continuity, independent of the download digest. A signed installation
//! must never silently return to unsigned updates or switch to a different certificate.

use std::path::Path;
use std::time::Duration;

/// What Windows says about who made an installer. Only an accepted one may ever start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Publisher {
    Accepted,
    Refused,
    /// There was no answer: Windows was too slow, or the check itself broke.
    Unknown,
}

#[cfg(windows)]
pub(super) fn check(path: &Path, patience: Duration) -> Publisher {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::time::Instant;
    use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};

    let run = || -> std::io::Result<Publisher> {
        let windows = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")?;
        let root: String = windows.get_value("SystemRoot")?;
        let home = Path::new(&root).join(r"System32\WindowsPowerShell\v1.0");
        let mut child = Command::new(home.join("powershell.exe"))
            .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", include_str!("publisher.ps1")])
            .env("PROMETHEUS_INSTALLER", path)
            .env("PROMETHEUS_CURRENT_APP", std::env::current_exe()?)
            .env("PSModulePath", home.join("Modules"))
            .current_dir(&home)
            .creation_flags(0x08000000) // CREATE_NO_WINDOW
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
        let until = Instant::now() + patience;
        while Instant::now() < until {
            if let Some(status) = child.try_wait()? {
                // only an explicit answer counts, and an error of PowerShell itself ends with 1
                return Ok(match status.code() {
                    Some(23) => Publisher::Accepted,
                    Some(24) => Publisher::Refused,
                    _ => Publisher::Unknown,
                });
            }
            std::thread::sleep(Duration::from_millis(40));
        }
        let _ = child.kill();
        let _ = child.wait();
        Ok(Publisher::Unknown)
    };
    run().unwrap_or(Publisher::Unknown)
}

#[cfg(not(windows))]
pub(super) fn check(_: &Path, _: Duration) -> Publisher { Publisher::Refused }

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn windows_answers_for_an_unsigned_installer_and_no_answer_is_not_a_yes() {
        let unsigned = std::env::current_exe().unwrap();
        assert_eq!(check(&unsigned, Duration::from_secs(90)), Publisher::Accepted);
        assert_eq!(check(&unsigned, Duration::ZERO), Publisher::Unknown);
        assert_eq!(check(&unsigned.with_file_name("not there.exe"), Duration::from_secs(90)), Publisher::Unknown);
    }
}
