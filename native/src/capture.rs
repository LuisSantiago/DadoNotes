use base64::{engine::general_purpose::STANDARD, Engine};
use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
#[cfg(target_os = "linux")]
fn available(name: &str) -> bool {
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).any(|d| d.join(name).is_file()))
        .unwrap_or(false)
}
#[cfg(not(target_os = "windows"))]
fn run(mut cmd: Command) -> Result<bool, String> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    run_capture_process(cmd).map(|status| status.success())
}
fn run_capture_process(mut cmd: Command) -> Result<std::process::ExitStatus, String> {
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Screenshot tool could not start: {e}"))?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {}
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e.to_string());
            }
        }
        if start.elapsed() > Duration::from_secs(180) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Screenshot timed out".into());
        }
        std::thread::sleep(Duration::from_millis(75));
    }
}
#[cfg(target_os = "linux")]
fn capture_command(path: &Path) -> Result<bool, String> {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .to_lowercase();
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
    if desktop.contains("kde") && available("spectacle") {
        let mut c = Command::new("spectacle");
        c.args(["-r", "-b", "-n", "-o"]).arg(path);
        return run(c);
    }
    if desktop.contains("gnome") && available("gnome-screenshot") {
        let mut c = Command::new("gnome-screenshot");
        c.args(["-a", "-f"]).arg(path);
        return run(c);
    }
    if wayland && available("grim") && available("slurp") {
        let area_path = path.with_extension("region");
        let mut selector = Command::new("sh");
        selector
            .arg("-c")
            .arg("slurp > \"$1\"")
            .arg("dadonotes")
            .arg(&area_path);
        if !run(selector)? {
            return Ok(false);
        }
        let area = fs::read_to_string(area_path).map_err(|e| e.to_string())?;
        let area = area.trim();
        if area.len() > 128
            || !area
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '-' | ',' | ' ' | 'x'))
        {
            return Err("Invalid screenshot region".into());
        }
        let mut c = Command::new("grim");
        c.arg("-g").arg(area).arg(path);
        return run(c);
    }
    if available("xfce4-screenshooter") {
        let mut c = Command::new("xfce4-screenshooter");
        c.args(["-r", "-s"]).arg(path);
        return run(c);
    }
    if available("gnome-screenshot") {
        let mut c = Command::new("gnome-screenshot");
        c.args(["-a", "-f"]).arg(path);
        return run(c);
    }
    if !wayland && available("import") {
        let mut c = Command::new("import");
        c.arg(path);
        return run(c);
    }
    Err("No compatible screenshot tool. Use your system screenshot shortcut, then paste into a note.".into())
}
#[cfg(target_os = "macos")]
fn capture_command(path: &Path) -> Result<bool, String> {
    let mut c = Command::new("/usr/sbin/screencapture");
    c.args(["-i", "-s", "-x", "-t", "png"]).arg(path);
    run(c)
}
#[cfg(target_os = "windows")]
fn windows_capture(path: &Path, self_test: bool) -> Result<bool, String> {
    use std::path::PathBuf;
    use std::{io::Read, os::windows::process::CommandExt};
    // Windows PowerShell expects UTF-16LE for EncodedCommand. Passing the fixed,
    // embedded script this way avoids -Command's extra command-line quote parsing.
    let script = include_str!("../../src-tauri/src/capture_windows.ps1");
    let encoded = STANDARD.encode(
        script
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    let system_root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .ok_or("Windows system directory unavailable")?;
    let powershell = system_root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let diagnostics = tempfile::tempfile().map_err(|e| e.to_string())?;
    let mut c = Command::new(powershell);
    c.creation_flags(0x08000000)
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-STA",
            "-EncodedCommand",
        ])
        .arg(encoded)
        .env("DADONOTES_CAPTURE", path)
        .env_remove("DADONOTES_CAPTURE_SELF_TEST")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(diagnostics.try_clone().map_err(|e| e.to_string())?);
    if self_test {
        c.env("DADONOTES_CAPTURE_SELF_TEST", "1");
    }
    match run_capture_process(c)?.code() {
        Some(0) if path.is_file() => Ok(true),
        Some(3) if !self_test => Ok(false),
        status => {
            use std::io::{Seek, SeekFrom};
            let mut readable = diagnostics;
            let mut bytes = Vec::new();
            if readable.seek(SeekFrom::Start(0)).is_ok() {
                let _ = readable.take(1024).read_to_end(&mut bytes);
            }
            let diagnostic = String::from_utf8_lossy(&bytes);
            let detail = diagnostic
                .trim()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            Err(format!("Windows screenshot tool failed ({status:?}). {detail} Use Win+Shift+S, then paste into a note."))
        }
    }
}
#[cfg(target_os = "windows")]
fn capture(path: &Path) -> Result<Option<String>, String> {
    if !windows_capture(path, false)? {
        return Ok(None);
    }
    read_capture(path)
}
#[cfg(not(target_os = "windows"))]
fn capture(path: &Path) -> Result<Option<String>, String> {
    let success = capture_command(path)?;
    if !success {
        return Err("Screenshot cancelled or system capture tool failed. You can paste a screenshot instead.".into());
    }
    if !path.is_file() {
        return Ok(None);
    }
    read_capture(path)
}
#[cfg(all(test, target_os = "windows"))]
mod windows_capture_tests {
    use super::*;
    #[test]
    fn helper_runs_under_windows_powershell_and_encodes_a_cropped_png() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("capture with spaces.png");
        assert!(windows_capture(&path, true).unwrap());
        assert!(read_capture(&path)
            .unwrap()
            .unwrap()
            .starts_with("data:image/png;base64,"));
    }
}
fn read_capture(path: &Path) -> Result<Option<String>, String> {
    let size = fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size == 0 {
        return Ok(None);
    }
    if size > 15 * 1024 * 1024 {
        return Err("Screenshot exceeds 15 MB; select a smaller region.".into());
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("Capture was not a PNG image".into());
    }
    Ok(Some(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(bytes)
    )))
}

pub fn capture_native() -> Result<Option<String>, String> {
    #[cfg(target_os = "linux")]
    {
        let desktop = std::env::var("XDG_CURRENT_DESKTOP")
            .unwrap_or_default()
            .to_lowercase();
        if std::env::var_os("WAYLAND_DISPLAY").is_some()
            && !(desktop.contains("kde") && available("spectacle"))
            && !(available("grim") && available("slurp"))
        {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|e| e.to_string())?;
            return rt.block_on(async {
                tokio::time::timeout(Duration::from_secs(180), async {
                    use ashpd::desktop::screenshot::Screenshot;
                    let response = Screenshot::request()
                        .interactive(true)
                        .modal(true)
                        .send()
                        .await
                        .map_err(|e| e.to_string())?
                        .response()
                        .map_err(|e| e.to_string())?;
                    let path = response
                        .uri()
                        .to_file_path()
                        .map_err(|_| "Screenshot is not a local file")?;
                    read_capture(&path)
                })
                .await
                .map_err(|_| "Screenshot portal timed out".to_string())?
            });
        }
    }
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    capture(&dir.path().join("capture.png"))
}
