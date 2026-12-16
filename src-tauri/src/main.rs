#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod crypto;
mod drive;
mod feedback;
mod storage;
use rusqlite::Connection;
use serde_json::Value;
use std::sync::Mutex;
use tauri::{AppHandle,Emitter,Manager,State,menu::{Menu,MenuItem},tray::TrayIconBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt,ShortcutState,Shortcut};
use zeroize::Zeroizing;
const EMPTY:&str=r#"{"version":3,"notes":[],"folders":[],"theme":"system","lang":"en"}"#;
#[derive(Default)]struct Runtime{token:tokio::sync::Mutex<Option<drive::Session>>,warnings:Mutex<String>,oauth:tokio::sync::Mutex<()>,clipboard:Mutex<Option<arboard::Clipboard>>}
fn db(app:&AppHandle)->Result<Connection,String>{let dir=app.path().app_data_dir().map_err(|e|e.to_string())?;std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;let c=Connection::open(dir.join("notes.sqlite3")).map_err(|e|e.to_string())?;c.busy_timeout(std::time::Duration::from_secs(5)).map_err(|e|e.to_string())?;storage::init(&c)?;Ok(c)}
fn validate(data:&str)->Result<(),String>{storage::validate(data).map(|_|())}
#[tauri::command]async fn load_workspace(app:AppHandle)->Result<String,String>{tauri::async_runtime::spawn_blocking(move||storage::load(&db(&app)?,EMPTY)).await.map_err(|_|"Storage worker failed".to_string())?}
#[tauri::command]async fn save_workspace(app:AppHandle,data:String)->Result<(),String>{tauri::async_runtime::spawn_blocking(move||storage::save(&mut db(&app)?,&data)).await.map_err(|_|"Storage worker failed".to_string())?}
#[tauri::command]async fn encrypt_backup(data:String,password:String)->Result<String,String>{validate(&data)?;tauri::async_runtime::spawn_blocking(move||crypto::encrypt(&data,&Zeroizing::new(password))).await.map_err(|_|"Encryption worker failed".to_string())?}
#[tauri::command]async fn decrypt_backup(encrypted:String,password:String)->Result<String,String>{tauri::async_runtime::spawn_blocking(move||{let data=crypto::decrypt(&encrypted,&Zeroizing::new(password))?;validate(&data)?;Ok(data)}).await.map_err(|_|"Decryption worker failed".to_string())?}
fn with_clipboard<T>(state:&Runtime,f:impl FnOnce(&mut arboard::Clipboard)->Result<T,arboard::Error>)->Result<T,String>{let mut slot=state.clipboard.lock().map_err(|_|"Clipboard unavailable".to_string())?;if slot.is_none(){*slot=Some(arboard::Clipboard::new().map_err(|e|e.to_string())?);}f(slot.as_mut().unwrap()).map_err(|e|e.to_string())}
#[tauri::command]fn copy_text(state:State<'_,Runtime>,text:String)->Result<(),String>{with_clipboard(&state,|c|c.set_text(text))}
#[tauri::command]fn read_clipboard(state:State<'_,Runtime>)->Result<String,String>{with_clipboard(&state,|c|c.get_text())}
#[tauri::command]fn quit_app(app:AppHandle,state:State<'_,Runtime>){if let Ok(mut c)=state.clipboard.lock(){c.take();}app.exit(0);}
#[tauri::command]fn shortcut_status(state:State<'_,Runtime>)->String{state.warnings.lock().map(|s|s.clone()).unwrap_or_default()}
fn configured_client()->Option<(&'static str,&'static str)>{let id=option_env!("DADO_GOOGLE_CLIENT_ID").unwrap_or("").trim();let secret=option_env!("DADO_GOOGLE_CLIENT_SECRET").unwrap_or("").trim();if id.is_empty()||secret.is_empty(){None}else{Some((id,secret))}}
#[tauri::command]fn drive_configured()->bool{configured_client().is_some()}
#[tauri::command]async fn connect_drive(app:AppHandle,state:State<'_,Runtime>,client_id:String,client_secret:String)->Result<(),String>{let _guard=state.oauth.try_lock().map_err(|_|"Authorization already running".to_string())?;let (id,secret)=if let Some((id,secret))=configured_client(){(id.to_string(),secret.to_string())}else{(client_id,client_secret)};if id.trim().is_empty()||secret.trim().is_empty(){return Err("Google Desktop OAuth client is not configured".into());}let session=drive::authorize(app,id,Zeroizing::new(secret)).await?;*state.token.lock().await=Some(session);Ok(())}
async fn token(state:&Runtime)->Result<Zeroizing<String>,String>{let mut guard=state.token.lock().await;let session=guard.as_mut().ok_or_else(||"Connect Google Drive first".to_string())?;session.access().await}
#[tauri::command]async fn disconnect_drive(state:State<'_,Runtime>)->Result<(),String>{*state.token.lock().await=None;Ok(())}
#[tauri::command]async fn upload_backup(state:State<'_,Runtime>,encrypted:String)->Result<(),String>{if encrypted.len()>storage::MAX_ENVELOPE{return Err("Backup too large".into());}let v:Value=serde_json::from_str(&encrypted).map_err(|_|"Invalid backup envelope".to_string())?;if v["format"]!="DadoNotes-AES256GCM-Argon2id"||v["version"]!=1{return Err("Only encrypted backup envelopes may be uploaded".into());}let t=token(&state).await?;drive::upload(&t,encrypted).await}
#[tauri::command]async fn download_backup(state:State<'_,Runtime>)->Result<String,String>{let t=token(&state).await?;drive::download(&t).await}
fn show(app:&AppHandle){if let Some(w)=app.get_webview_window("main"){let _=w.show();let _=w.unminimize();let _=w.set_focus();}}
fn action(app:&AppHandle,a:&str){if a!="copy"{show(app);}if a!="show"{let _=app.emit("dado-action",a);}}
fn main(){
 tauri::Builder::default().manage(Runtime::default())
 .plugin(tauri_plugin_single_instance::init(|app,_,_|show(app)))
 .plugin(tauri_plugin_opener::init())
 .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(|app,shortcut,event|{if event.state()==ShortcutState::Pressed{for (key,a) in [("CommandOrControl+Alt+C","new"),("CommandOrControl+Alt+V","clipboard"),("CommandOrControl+Alt+X","copy"),("CommandOrControl+Alt+N","show")]{if key.parse::<Shortcut>().ok().as_ref()==Some(shortcut){action(app,a);break;}}}}).build())
 .setup(|app|{
  let mut warnings=Vec::new();
  for key in ["CommandOrControl+Alt+C","CommandOrControl+Alt+V","CommandOrControl+Alt+X","CommandOrControl+Alt+N"]{if let Err(e)=app.global_shortcut().register(key){warnings.push(format!("{key}: {e}"));}}
  if let Ok(mut s)=app.state::<Runtime>().warnings.lock(){*s=warnings.join("\n");}
  let open=MenuItem::with_id(app,"show","Show DadoNotes",true,None::<&str>)?;
  let new=MenuItem::with_id(app,"new","New note",true,None::<&str>)?;
  let clipboard=MenuItem::with_id(app,"clipboard","New from clipboard",true,None::<&str>)?;
  let copy=MenuItem::with_id(app,"copy","Copy selected note",true,None::<&str>)?;
  let quit=MenuItem::with_id(app,"quit","Quit DadoNotes",true,None::<&str>)?;
  let menu=Menu::with_items(app,&[&open,&new,&clipboard,&copy,&quit])?;
  let mut tray=TrayIconBuilder::new().menu(&menu).tooltip("DadoNotes").on_menu_event(|app,event|{action(app,event.id.as_ref());});
  if let Some(icon)=app.default_window_icon(){tray=tray.icon(icon.clone());}
  tray.build(app)?;
  Ok(())
 })
 .on_window_event(|w,event|{if let tauri::WindowEvent::CloseRequested{api,..}=event{api.prevent_close();let _=w.hide();}})
 .invoke_handler(tauri::generate_handler![feedback::feedback_available,feedback::submit_feedback,load_workspace,save_workspace,encrypt_backup,decrypt_backup,copy_text,read_clipboard,shortcut_status,quit_app,drive_configured,connect_drive,disconnect_drive,upload_backup,download_backup])
 .run(tauri::generate_context!()).expect("DadoNotes startup failed");
}
