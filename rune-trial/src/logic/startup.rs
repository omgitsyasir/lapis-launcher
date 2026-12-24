//! Start-with-OS registration and verification via the Windows `Run` registry key.
//!
//! Uses the standard `reg` command (no unsafe Win32 calls). On non-Windows platforms these
//! helpers report unsupported/false without side effects.

use std::path::Path;

pub const STARTUP_REG_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
pub const STARTUP_VALUE_NAME: &str = "LapisLauncher";

/// True when `query_output` (from `reg query`) lists a registration for `exe`.
pub fn registration_matches(query_output: &str, exe: &Path) -> bool {
    let exe_text = exe.to_string_lossy().to_ascii_lowercase();
    let needle = exe_text
        .strip_prefix('"')
        .unwrap_or(&exe_text)
        .trim_matches('"');
    let lower = query_output.to_ascii_lowercase();
    lower.contains(STARTUP_VALUE_NAME.to_ascii_lowercase().as_str())
        && !needle.is_empty()
        && lower.contains(needle)
}

/// `reg.exe` without the console window it would otherwise flash.
#[cfg(target_os = "windows")]
fn reg() -> std::process::Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut command = std::process::Command::new("reg");
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

/// Queries whether Lapis Launcher is registered to start with the OS.
pub fn query_registered(exe: &Path) -> bool {
    #[cfg(target_os = "windows")]
    {
        let output = reg()
            .args(["query", STARTUP_REG_KEY, "/v", STARTUP_VALUE_NAME])
            .output();
        output
            .ok()
            .filter(|o| o.status.success())
            .map(|o| registration_matches(&String::from_utf8_lossy(&o.stdout), exe))
            .unwrap_or(false)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = exe;
        false
    }
}

/// Enables or disables start-with-OS and returns the verified registration state.
pub fn set_registered(enabled: bool, exe: &Path) -> Result<bool, String> {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = reg();
        if enabled {
            let quoted = format!("\"{}\"", exe.display());
            cmd.args([
                "add",
                STARTUP_REG_KEY,
                "/v",
                STARTUP_VALUE_NAME,
                "/t",
                "REG_SZ",
                "/d",
                &quoted,
                "/f",
            ]);
        } else {
            cmd.args(["delete", STARTUP_REG_KEY, "/v", STARTUP_VALUE_NAME, "/f"]);
        }
        let output = cmd
            .output()
            .map_err(|err| format!("Could not run reg.exe: {err}"))?;
        if enabled && !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            return Err(format!("Registry write failed: {stderr}"));
        }
        Ok(query_registered(exe))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (enabled, exe);
        Err("Start with OS is only available on Windows. On Linux use your desktop's autostart (XDG autostart) with `lapis-launcher --kiosk`.".to_owned())
    }
}

/// Human-readable status label for the startup verification state.
pub fn startup_status_label(verified: Option<bool>, enabled: bool) -> (&'static str, &'static str) {
    match (verified, enabled) {
        (Some(true), _) => ("Registered", "ok"),
        (Some(false), true) => ("Not registered (needs repair)", "warn"),
        (Some(false), false) => ("Not registered", "muted"),
        (None, true) => ("Desired on (not verified)", "warn"),
        (None, false) => ("Unknown", "muted"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_registry_query_output() {
        let out = "HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\r\n    LapisLauncher    REG_SZ    \"C:\\Program Files\\Lapis Launcher\\lapis-launcher.exe\"\r\n";
        assert!(registration_matches(
            out,
            Path::new(r"C:\Program Files\Lapis Launcher\lapis-launcher.exe")
        ));
        assert!(!registration_matches(
            out,
            Path::new(r"D:\Other\lapis-launcher.exe")
        ));
        assert!(!registration_matches(out, Path::new("")));
        assert!(!registration_matches(
            "ERROR: not found",
            Path::new("x.exe")
        ));
    }

    #[test]
    fn status_labels_cover_states() {
        assert_eq!(startup_status_label(Some(true), true).0, "Registered");
        assert_eq!(
            startup_status_label(Some(false), true).0,
            "Not registered (needs repair)"
        );
        assert_eq!(startup_status_label(None, false).0, "Unknown");
    }
}
