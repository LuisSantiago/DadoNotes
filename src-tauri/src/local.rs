use base64::{engine::general_purpose::STANDARD,Engine};
use std::{fs,process::{Command,Stdio},path::Path,time::{Duration,Instant}};
use tauri::{AppHandle,Manager};
#[cfg(target_os="linux")]
fn available(name:&str)->bool{std::env::var_os("PATH").map(|p|std::env::split_paths(&p).any(|d|d.join(name).is_file())).unwrap_or(false)}
#[cfg(not(target_os="windows"))]
fn run(mut cmd:Command)->Result<bool,String>{
 cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
 run_capture_process(cmd).map(|status|status.success())
}
fn run_capture_process(mut cmd:Command)->Result<std::process::ExitStatus,String>{
 let mut child=cmd.spawn().map_err(|e|format!("Screenshot tool could not start: {e}"))?;let start=Instant::now();
 loop{match child.try_wait(){Ok(Some(status))=>return Ok(status),Ok(None)=>{},Err(e)=>{let _=child.kill();let _=child.wait();return Err(e.to_string());}}if start.elapsed()>Duration::from_secs(180){let _=child.kill();let _=child.wait();return Err("Screenshot timed out".into());}std::thread::sleep(Duration::from_millis(75));}
}
#[cfg(target_os="linux")]
fn capture_command(path:&Path)->Result<bool,String>{
 let desktop=std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_lowercase();let wayland=std::env::var_os("WAYLAND_DISPLAY").is_some();
 if desktop.contains("kde")&&available("spectacle"){let mut c=Command::new("spectacle");c.args(["-r","-b","-n","-o"]).arg(path);return run(c)}
 if desktop.contains("gnome")&&available("gnome-screenshot"){let mut c=Command::new("gnome-screenshot");c.args(["-a","-f"]).arg(path);return run(c)}
 if wayland&&available("grim")&&available("slurp"){
  let area_path=path.with_extension("region");let mut selector=Command::new("sh");selector.arg("-c").arg("slurp > \"$1\"").arg("dadonotes").arg(&area_path);if !run(selector)?{return Ok(false)}
  let area=fs::read_to_string(area_path).map_err(|e|e.to_string())?;let area=area.trim();if area.len()>128||!area.chars().all(|c|c.is_ascii_digit()||matches!(c,'-'|','|' '|'x')){return Err("Invalid screenshot region".into())}
  let mut c=Command::new("grim");c.arg("-g").arg(area).arg(path);return run(c)
 }
 if available("xfce4-screenshooter"){let mut c=Command::new("xfce4-screenshooter");c.args(["-r","-s"]).arg(path);return run(c)}
 if available("gnome-screenshot"){let mut c=Command::new("gnome-screenshot");c.args(["-a","-f"]).arg(path);return run(c)}
 if !wayland&&available("import"){let mut c=Command::new("import");c.arg(path);return run(c)}
 Err("No compatible screenshot tool. Use your system screenshot shortcut, then paste into a note.".into())
}
#[cfg(target_os="macos")]
fn capture_command(path:&Path)->Result<bool,String>{let mut c=Command::new("/usr/sbin/screencapture");c.args(["-i","-s","-x","-t","png"]).arg(path);run(c)}
#[cfg(target_os="windows")]
fn windows_capture(path:&Path,self_test:bool)->Result<bool,String>{
 use std::{io::Read, os::windows::process::CommandExt};
 use std::path::PathBuf;
 // Windows PowerShell expects UTF-16LE for EncodedCommand. Passing the fixed,
 // embedded script this way avoids -Command's extra command-line quote parsing.
 let script=include_str!("capture_windows.ps1");
 let encoded=STANDARD.encode(script.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>());
 let system_root=std::env::var_os("SystemRoot").map(PathBuf::from).ok_or("Windows system directory unavailable")?;
 let powershell=system_root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
 let diagnostics=tempfile::tempfile().map_err(|e|e.to_string())?;
 let mut c=Command::new(powershell);
 c.creation_flags(0x08000000)
  .args(["-NoLogo","-NoProfile","-NonInteractive","-STA","-EncodedCommand"])
  .arg(encoded)
  .env("DADONOTES_CAPTURE",path)
  .env_remove("DADONOTES_CAPTURE_SELF_TEST")
  .stdin(Stdio::null()).stdout(Stdio::null())
  .stderr(diagnostics.try_clone().map_err(|e|e.to_string())?);
 if self_test {c.env("DADONOTES_CAPTURE_SELF_TEST","1");}
 match run_capture_process(c)?.code() {
  Some(0) if path.is_file()=>Ok(true),
  Some(3) if !self_test=>Ok(false),
  status=>{
   use std::io::{Seek,SeekFrom};
   let mut readable=diagnostics;
   let mut bytes=Vec::new();
   if readable.seek(SeekFrom::Start(0)).is_ok(){let _=readable.take(1024).read_to_end(&mut bytes);}
   let diagnostic=String::from_utf8_lossy(&bytes);
   let detail=diagnostic.trim().split_whitespace().collect::<Vec<_>>().join(" ");
   Err(format!("Windows screenshot tool failed ({status:?}). {detail} Use Win+Shift+S, then paste into a note."))
  }
 }
}
#[cfg(target_os="windows")]
fn capture(path:&Path)->Result<Option<String>,String>{
 if !windows_capture(path,false)? {return Ok(None)}
 read_capture(path)
}
#[cfg(not(target_os="windows"))]
fn capture(path:&Path)->Result<Option<String>,String>{
 let success=capture_command(path)?;if !success{return Err("Screenshot cancelled or system capture tool failed. You can paste a screenshot instead.".into())}if !path.is_file(){return Ok(None)}
 read_capture(path)
}
#[cfg(all(test,target_os="windows"))]
mod windows_capture_tests {
 use super::*;
 #[test]
 fn helper_runs_under_windows_powershell_and_encodes_a_cropped_png(){
  let dir=tempfile::tempdir().unwrap();
  let path=dir.path().join("capture with spaces.png");
  assert!(windows_capture(&path,true).unwrap());
  assert!(read_capture(&path).unwrap().unwrap().starts_with("data:image/png;base64,"));
 }
}
fn read_capture(path:&Path)->Result<Option<String>,String>{
 let size=fs::metadata(path).map_err(|e|e.to_string())?.len();if size==0{return Ok(None)}if size>15*1024*1024{return Err("Screenshot exceeds 15 MB; select a smaller region.".into())}
 let bytes=fs::read(path).map_err(|e|e.to_string())?;if !bytes.starts_with(b"\x89PNG\r\n\x1a\n"){return Err("Capture was not a PNG image".into())}Ok(Some(format!("data:image/png;base64,{}",STANDARD.encode(bytes))))
}
#[cfg(target_os="linux")]
async fn portal_capture()->Result<Option<String>,String>{
 use ashpd::desktop::screenshot::Screenshot;
 let response=Screenshot::request().interactive(true).modal(true).send().await.map_err(|e|format!("Screenshot portal: {e}"))?.response().map_err(|e|format!("Screenshot portal: {e}"))?;
 let uri=url::Url::parse(response.uri().as_str()).map_err(|_|"Invalid screenshot URI")?;
 let path=uri.to_file_path().map_err(|_|"Screenshot portal did not return a local file")?;
 tauri::async_runtime::spawn_blocking(move||read_capture(&path)).await.map_err(|_|"Screenshot reader failed".to_string())?
}
#[cfg(target_os="linux")]
fn prefer_portal()->bool{
 let desktop=std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_lowercase();
 std::env::var_os("WAYLAND_DISPLAY").is_some()&&!(desktop.contains("kde")&&available("spectacle"))&&!(available("grim")&&available("slurp"))
}
#[tauri::command]
pub async fn capture_region(app:AppHandle)->Result<Option<String>,String>{
 let w=app.get_webview_window("main").ok_or("Window unavailable")?;
 // Do not hide the window: a failed or cancelled OS capture must never make the app disappear.
 // Minimize a visible window, then restore it on every outcome.
 if w.is_visible().unwrap_or(false){let _=w.minimize();}
 tokio::time::sleep(Duration::from_millis(350)).await;
 let result=async {
  #[cfg(target_os="linux")]
  if prefer_portal(){return tokio::time::timeout(Duration::from_secs(180),portal_capture()).await.map_err(|_|"Screenshot portal timed out".to_string())?;}
  tauri::async_runtime::spawn_blocking(move||{let dir=tempfile::tempdir().map_err(|e|e.to_string())?;capture(&dir.path().join("capture.png"))}).await.map_err(|_|"Capture worker failed".to_string())?
 }.await;
 let _=w.show();let _=w.unminimize();let _=w.set_focus();result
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

pub fn daily_backup(app:&AppHandle,c:&rusqlite::Connection)->Result<(),String>{
 use std::io::Write;
 let dir=app.path().app_data_dir().map_err(|e|e.to_string())?.join("backups");
 fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
 #[cfg(unix)] {use std::os::unix::fs::PermissionsExt;fs::set_permissions(&dir,fs::Permissions::from_mode(0o700)).map_err(|e|e.to_string())?;}
 let day=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_secs()/86400;
 let path=dir.join(format!("daily-{day}.json"));
 if path.exists(){return Ok(())}
 let data=crate::storage::load(c,crate::EMPTY)?;
 let mut temp=tempfile::NamedTempFile::new_in(&dir).map_err(|e|e.to_string())?;
 temp.write_all(data.as_bytes()).map_err(|e|e.to_string())?;
 temp.as_file().sync_all().map_err(|e|e.to_string())?;
 if let Err(e)=temp.persist_noclobber(&path){if !path.exists(){return Err(e.to_string())}}
 let mut backups=fs::read_dir(&dir).map_err(|e|e.to_string())?.filter_map(Result::ok).filter_map(|e|{let name=e.file_name();let n=name.to_str()?.strip_prefix("daily-")?.strip_suffix(".json")?.parse::<u64>().ok()?;Some((n,e.path()))}).collect::<Vec<_>>();
 backups.sort_by_key(|(n,_)|std::cmp::Reverse(*n));
 for (_,path) in backups.into_iter().skip(7){fs::remove_file(path).map_err(|e|e.to_string())?;}Ok(())
}

#[tauri::command]
pub async fn import_documents()->Result<Vec<(String,String,bool)>,String>{
 tauri::async_runtime::spawn_blocking(move||{
  use std::io::Read;
  let Some(paths)=rfd::FileDialog::new().add_filter("Text / Markdown",&["txt","md","markdown"]).pick_files() else{return Ok(vec![])};
  if paths.len()>100{return Err("Select at most 100 files".into());}
  let mut result=Vec::new();let mut total=0usize;
  for path in paths{
   let f=fs::File::open(&path).map_err(|e|e.to_string())?;
   if !f.metadata().map_err(|e|e.to_string())?.is_file(){return Err("Invalid document".into());}
   let mut text=String::new();f.take(5*1024*1024+1).read_to_string(&mut text).map_err(|e|e.to_string())?;
   total+=text.len();if text.len()>5*1024*1024||total>20*1024*1024{return Err("Documents too large".into());}
   let name=path.file_stem().and_then(|v|v.to_str()).unwrap_or("Imported").to_string();let md=matches!(path.extension().and_then(|v|v.to_str()).map(str::to_ascii_lowercase).as_deref(),Some("md"|"markdown"));
   result.push((name,text,md));
  }
  Ok(result)
 }).await.map_err(|_|"Import worker failed".to_string())?
}
#[tauri::command]
pub async fn export_document(name:String,data:String,markdown:bool)->Result<bool,String>{
 tauri::async_runtime::spawn_blocking(move||{
  use std::io::Write;
  if data.len()>20*1024*1024{return Err("Document too large".into());}
  let name:String=name.chars().filter(|c|!c.is_control()&&!matches!(c,'/'|'\\'|':'|'*'|'?'|'"'|'<'|'>'|'|')).take(100).collect();
  let ext=if markdown{"md"}else{"txt"};let filename=format!("{}.{}",if name.trim().is_empty(){"DadoNotes"}else{&name},ext);
  let Some(path)=rfd::FileDialog::new().add_filter("Document",&[ext]).set_file_name(filename).save_file() else{return Ok(false)};
  let mut f=tempfile::NamedTempFile::new_in(path.parent().ok_or("Invalid destination")?).map_err(|e|e.to_string())?;
  f.write_all(data.as_bytes()).map_err(|e|e.to_string())?;f.as_file().sync_all().map_err(|e|e.to_string())?;f.persist(path).map_err(|e|e.to_string())?;Ok(true)
 }).await.map_err(|_|"Export worker failed".to_string())?
}
