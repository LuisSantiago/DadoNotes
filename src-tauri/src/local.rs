use base64::{engine::general_purpose::STANDARD,Engine};
use std::{fs,process::Command,path::Path};
use tauri::{AppHandle,Manager};
fn available(name:&str)->bool{std::env::var_os("PATH").map(|p|std::env::split_paths(&p).any(|d|d.join(name).is_file())).unwrap_or(false)}
fn capture(path:&Path)->Result<Option<String>,String>{
 let desktop=std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_lowercase();
 let wayland=std::env::var_os("WAYLAND_DISPLAY").is_some();
 let mut cmd=if desktop.contains("kde")&&available("spectacle"){let mut c=Command::new("spectacle");c.args(["-r","-b","-n","-o"]).arg(path);c}
 else if desktop.contains("gnome")&&available("gnome-screenshot"){let mut c=Command::new("gnome-screenshot");c.args(["-a","-f"]).arg(path);c}
 else if available("grim")&&available("slurp")&&wayland{let area=Command::new("slurp").output().map_err(|e|e.to_string())?;if !area.status.success(){return Ok(None)}let mut c=Command::new("grim");c.arg("-g").arg(String::from_utf8_lossy(&area.stdout).trim()).arg(path);c}
 else if available("xfce4-screenshooter"){let mut c=Command::new("xfce4-screenshooter");c.args(["-r","-s"]).arg(path);c}
 else if available("gnome-screenshot"){let mut c=Command::new("gnome-screenshot");c.args(["-a","-f"]).arg(path);c}
 else if !wayland&&available("import"){let mut c=Command::new("import");c.arg(path);c}
 else{return Err("No compatible region capture tool. Install gnome-screenshot, spectacle, xfce4-screenshooter or grim + slurp for your desktop.".into())};
 let status=cmd.status().map_err(|e|e.to_string())?;
 if !status.success()||!path.is_file(){return Ok(None)}
 let size=fs::metadata(path).map_err(|e|e.to_string())?.len();if size==0{return Ok(None)}if size>15*1024*1024{return Err("Screenshot exceeds 15 MB; select a smaller region.".into())}
 let bytes=fs::read(path).map_err(|e|e.to_string())?;
 if !bytes.starts_with(b"\x89PNG\r\n\x1a\n"){return Err("Capture was not a PNG image".into())}
 Ok(Some(format!("data:image/png;base64,{}",STANDARD.encode(bytes))))
}
#[tauri::command]
pub async fn capture_region(app:AppHandle)->Result<Option<String>,String>{
 let w=app.get_webview_window("main").ok_or("Window unavailable")?;
 let visible=w.is_visible().unwrap_or(false);w.hide().map_err(|e|e.to_string())?;
 let result=tauri::async_runtime::spawn_blocking(move||{std::thread::sleep(std::time::Duration::from_millis(300));let dir=tempfile::tempdir().map_err(|e|e.to_string())?;capture(&dir.path().join("capture.png"))}).await.map_err(|_|"Capture worker failed".to_string());
 if visible||matches!(&result,Ok(Ok(Some(_)))){let _=w.show();let _=w.unminimize();let _=w.set_focus();}
 result?
}
#[tauri::command]
pub async fn export_local(data:String,encrypted:bool)->Result<bool,String>{
 if data.len()>crate::storage::MAX_ENVELOPE{return Err("Backup too large".into())}
 tauri::async_runtime::spawn_blocking(move||{let (name,ext)=if encrypted{("DadoNotes.dadonotes","dadonotes")}else{("DadoNotes.json","json")};let Some(path)=rfd::FileDialog::new().add_filter("DadoNotes",&[ext]).set_file_name(name).save_file() else{return Ok(false)};let parent=path.parent().ok_or("Invalid destination")?;let mut f=tempfile::NamedTempFile::new_in(parent).map_err(|e|e.to_string())?;use std::io::Write;f.write_all(data.as_bytes()).map_err(|e|e.to_string())?;f.as_file().sync_all().map_err(|e|e.to_string())?;f.persist(path).map_err(|e|e.to_string())?;Ok(true)}).await.map_err(|_|"Export worker failed".to_string())?
}
#[tauri::command]
pub async fn import_local()->Result<Option<String>,String>{
 tauri::async_runtime::spawn_blocking(move||{let Some(path)=rfd::FileDialog::new().add_filter("DadoNotes",&["json","dadonotes"]).pick_file() else{return Ok(None)};if fs::metadata(&path).map_err(|e|e.to_string())?.len()>crate::storage::MAX_ENVELOPE as u64{return Err("Backup too large".into())}fs::read_to_string(path).map(Some).map_err(|e|e.to_string())}).await.map_err(|_|"Import worker failed".to_string())?
}
