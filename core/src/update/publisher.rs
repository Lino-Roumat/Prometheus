//! Windows signature continuity, independent of the download digest. A signed installation
//! must never silently return to unsigned updates or switch to a different certificate.

#[cfg(windows)]
pub(super) fn check(path: &std::path::Path) -> bool {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};
    use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};

    let run = || -> std::io::Result<bool> {
        let windows = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")?;
        let root: String = windows.get_value("SystemRoot")?;
        let home = std::path::Path::new(&root).join(r"System32\WindowsPowerShell\v1.0");
        let mut child = Command::new(home.join("powershell.exe"))
            .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", include_str!("publisher.ps1")])
            .env("PROMETHEUS_INSTALLER", path)
            .env("PROMETHEUS_CURRENT_APP", std::env::current_exe()?)
            .env("PSModulePath", home.join("Modules"))
            .current_dir(&home)
            .creation_flags(0x08000000) // CREATE_NO_WINDOW
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
        let until = Instant::now() + Duration::from_secs(15);
        while Instant::now() < until {
            if let Some(status) = child.try_wait()? {
                return Ok(status.code() == Some(23)); // only an explicit approval counts
            }
            std::thread::sleep(Duration::from_millis(40));
        }
        let _ = child.kill();
        let _ = child.wait();
        Ok(false)
    };
    run().unwrap_or(false)
}

#[cfg(not(windows))]
pub(super) fn check(_: &std::path::Path) -> bool { false }
