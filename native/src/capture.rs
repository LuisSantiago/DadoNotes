use base64::{engine::general_purpose::STANDARD, Engine};
#[cfg(not(target_os = "windows"))]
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
#[cfg(not(target_os = "windows"))]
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
#[path = "capture_windows.rs"]
mod windows;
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
/// Keep the existing 2 MB per-attachment storage contract, with up to 4096px
/// detail. Lossless PNG first; detailed photographs may use JPEG.
pub fn encode_attachment(img: image::DynamicImage) -> Result<String, String> {
    use image::{
        codecs::{
            jpeg::JpegEncoder,
            png::{CompressionType, FilterType, PngEncoder},
        },
        ImageEncoder,
    };
    let mut img = if img.width() > 4096 || img.height() > 4096 {
        img.thumbnail(4096, 4096)
    } else {
        img
    };
    loop {
        let mut png = Vec::new();
        // Preserve transparency for imported artwork. Opaque screenshots need only RGB.
        let rgba = img.as_rgba8();
        let transparent = img.color().has_alpha()
            && match rgba {
                Some(pixels) => pixels.as_raw().chunks_exact(4).any(|p| p[3] != 255),
                None => true,
            };
        let encoder =
            PngEncoder::new_with_quality(&mut png, CompressionType::Fast, FilterType::Adaptive);
        if transparent {
            let pixels = img.to_rgba8();
            encoder
                .write_image(
                    &pixels,
                    pixels.width(),
                    pixels.height(),
                    image::ExtendedColorType::Rgba8,
                )
                .map_err(|e| e.to_string())?;
        } else {
            let pixels = img.to_rgb8();
            encoder
                .write_image(
                    &pixels,
                    pixels.width(),
                    pixels.height(),
                    image::ExtendedColorType::Rgb8,
                )
                .map_err(|e| e.to_string())?;
        }
        if png.len() <= 2_000_000 {
            return Ok(format!("data:image/png;base64,{}", STANDARD.encode(png)));
        }
        if !transparent {
            let mut jpeg = Vec::new();
            JpegEncoder::new_with_quality(&mut jpeg, 94)
                .encode_image(&img.to_rgb8())
                .map_err(|e| e.to_string())?;
            if jpeg.len() <= 2_000_000 {
                return Ok(format!("data:image/jpeg;base64,{}", STANDARD.encode(jpeg)));
            }
        }
        if img.width() <= 320 && img.height() <= 320 {
            return Err("Image too large".into());
        }
        img = img.thumbnail((img.width() * 3 / 4).max(1), (img.height() * 3 / 4).max(1));
    }
}
#[cfg(not(target_os = "windows"))]
fn read_capture(path: &Path) -> Result<Option<String>, String> {
    let size = fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size == 0 {
        return Ok(None);
    }
    if size > 64 * 1024 * 1024 {
        return Err("Screenshot exceeds 64 MB; select a smaller region.".into());
    }
    image::open(path)
        .map_err(|e| e.to_string())
        .and_then(encode_attachment)
        .map(Some)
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
    #[cfg(target_os = "windows")]
    {
        windows::capture_region()?
            .map(|img| encode_attachment(image::DynamicImage::ImageRgba8(img)))
            .transpose()
    }
    #[cfg(not(target_os = "windows"))]
    {
        let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
        capture(&dir.path().join("capture.png"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attachment_retains_resolution_and_transparency() {
        let img = image::RgbaImage::from_pixel(2048, 1024, image::Rgba([1, 2, 3, 80]));
        let uri = encode_attachment(image::DynamicImage::ImageRgba8(img)).unwrap();
        assert!(uri.starts_with("data:image/png;base64,"));
        let bytes = STANDARD.decode(uri.split_once(',').unwrap().1).unwrap();
        assert!(bytes.len() <= 2_000_000);
        let img = image::load_from_memory(&bytes).unwrap().to_rgba8();
        assert_eq!(img.dimensions(), (2048, 1024));
        assert_eq!(img.get_pixel(0, 0).0, [1, 2, 3, 80]);
    }
}
