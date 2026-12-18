#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod suite;
mod crypto;
mod feedback;
mod storage;
mod local;
use rusqlite::Connection;
use std::sync::{Mutex,atomic::{AtomicBool,Ordering}};
use tauri::{AppHandle,Emitter,Manager,State,menu::{Menu,MenuItem},tray::TrayIconBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt,ShortcutState,Shortcut};
use zeroize::Zeroizing;
const EMPTY:&str=r#"{"version":3,"notes":[],"folders":[],"theme":"system","lang":"en"}"#;
#[derive(Default)]struct Runtime{warnings:Mutex<String>,clipboard:Mutex<Option<arboard::Clipboard>>,frontend_ready:AtomicBool}
fn db(app:&AppHandle)->Result<Connection,String>{let dir=app.path().app_data_dir().map_err(|e|e.to_string())?;std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;let c=Connection::open(dir.join("notes.sqlite3")).map_err(|e|e.to_string())?;c.busy_timeout(std::time::Duration::from_secs(5)).map_err(|e|e.to_string())?;storage::init(&c)?;Ok(c)}
fn validate(data:&str)->Result<(),String>{storage::validate(data).map(|_|())}
#[tauri::command]async fn load_workspace(app:AppHandle)->Result<String,String>{tauri::async_runtime::spawn_blocking(move||storage::load(&db(&app)?,EMPTY)).await.map_err(|_|"Storage worker failed".to_string())?}
#[tauri::command]async fn save_workspace(app:AppHandle,data:String)->Result<(),String>{tauri::async_runtime::spawn_blocking(move||{let mut c=db(&app)?;storage::save(&mut c,&data)?;if let Err(e)=local::daily_backup(&app,&c){eprintln!("Local backup failed: {e}");}Ok(())}).await.map_err(|_|"Storage worker failed".to_string())?}
#[tauri::command]async fn encrypt_backup(data:String,password:String)->Result<String,String>{validate(&data)?;tauri::async_runtime::spawn_blocking(move||crypto::encrypt(&data,&Zeroizing::new(password))).await.map_err(|_|"Encryption worker failed".to_string())?}
#[tauri::command]async fn decrypt_backup(encrypted:String,password:String)->Result<String,String>{tauri::async_runtime::spawn_blocking(move||{let data=crypto::decrypt(&encrypted,&Zeroizing::new(password))?;validate(&data)?;Ok(data)}).await.map_err(|_|"Decryption worker failed".to_string())?}
fn with_clipboard<T>(state:&Runtime,f:impl FnOnce(&mut arboard::Clipboard)->Result<T,arboard::Error>)->Result<T,String>{let mut slot=state.clipboard.lock().map_err(|_|"Clipboard unavailable".to_string())?;if slot.is_none(){*slot=Some(arboard::Clipboard::new().map_err(|e|e.to_string())?);}f(slot.as_mut().unwrap()).map_err(|e|e.to_string())}
#[tauri::command]fn copy_text(state:State<'_,Runtime>,text:String)->Result<(),String>{with_clipboard(&state,|c|c.set_text(text))}
#[tauri::command]fn read_clipboard(state:State<'_,Runtime>)->Result<String,String>{with_clipboard(&state,|c|c.get_text())}
#[tauri::command]fn quit_app(app:AppHandle,state:State<'_,Runtime>){if let Ok(mut c)=state.clipboard.lock(){c.take();}app.exit(0);}
#[tauri::command]fn mark_frontend_ready(state:State<Runtime>){state.frontend_ready.store(true,Ordering::Release);}
#[tauri::command]fn shortcut_status(state:State<'_,Runtime>)->String{state.warnings.lock().map(|s|s.clone()).unwrap_or_default()}
fn show(app:&AppHandle){if let Some(w)=app.get_webview_window("main"){let _=w.show();let _=w.unminimize();let _=w.set_focus();}}
fn action(app:&AppHandle,a:&str){if a!="copy"&&a!="capture"{show(app);}if a!="show"{let _=app.emit("dado-action",a);}}
fn main(){
 tauri::Builder::default().manage(Runtime::default())
 .plugin(tauri_plugin_single_instance::init(|app,_,_|show(app)))
 .plugin(tauri_plugin_opener::init())
 .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(|app,shortcut,event|{if event.state()==ShortcutState::Pressed{for (key,a) in [("CommandOrControl+Alt+C","new"),("CommandOrControl+Alt+V","clipboard"),("CommandOrControl+Alt+X","copy"),("CommandOrControl+Alt+N","show"),("CommandOrControl+Alt+S","capture")]{if key.parse::<Shortcut>().ok().as_ref()==Some(shortcut){action(app,a);break;}}}}).build())
 .setup(|app|{
  let mut warnings=Vec::new();
  for key in ["CommandOrControl+Alt+C","CommandOrControl+Alt+V","CommandOrControl+Alt+X","CommandOrControl+Alt+N","CommandOrControl+Alt+S"]{if let Err(e)=app.global_shortcut().register(key){warnings.push(format!("{key}: {e}"));}}
  if let Ok(mut s)=app.state::<Runtime>().warnings.lock(){*s=warnings.join("\n");}
  let open=MenuItem::with_id(app,"show","Show DadoNotes",true,None::<&str>)?;
  let new=MenuItem::with_id(app,"new","New note",true,None::<&str>)?;
  let clipboard=MenuItem::with_id(app,"clipboard","New from clipboard",true,None::<&str>)?;
  let copy=MenuItem::with_id(app,"copy","Copy selected note",true,None::<&str>)?;
  let capture=MenuItem::with_id(app,"capture","Capture screen region / Capturar región",true,None::<&str>)?;
  let quit=MenuItem::with_id(app,"quit","Quit DadoNotes",true,None::<&str>)?;
  let menu=Menu::with_items(app,&[&open,&new,&clipboard,&copy,&capture,&quit])?;
  let mut tray=TrayIconBuilder::new().menu(&menu).tooltip("DadoNotes").on_menu_event(|app,event|{action(app,event.id.as_ref());});
  if let Some(icon)=app.default_window_icon(){tray=tray.icon(icon.clone());}
  tray.build(app)?;
  Ok(())
 })
 .on_window_event(|w,event|{if let tauri::WindowEvent::CloseRequested{api,..}=event{api.prevent_close();if w.state::<Runtime>().frontend_ready.load(Ordering::Acquire){let _=w.emit("dado-action","quit");}else{w.app_handle().exit(0);}}})
 .invoke_handler(tauri::generate_handler![suite::suite_build_info,suite::suite_releases,mark_frontend_ready,feedback::feedback_available,feedback::submit_feedback,load_workspace,save_workspace,encrypt_backup,decrypt_backup,copy_text,read_clipboard,shortcut_status,quit_app,local::capture_region,local::export_local,local::import_local,local::import_documents,local::export_document])
 .run(tauri::generate_context!()).expect("DadoNotes startup failed");
}
