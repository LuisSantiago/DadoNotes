#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod capture;
#[path = "../../src-tauri/src/crypto.rs"]
mod crypto;
#[path = "../../src-tauri/src/feedback.rs"]
mod feedback;
#[path = "../../src-tauri/src/storage.rs"]
mod storage;
mod suite_native;
use base64::{engine::general_purpose::STANDARD, Engine};
use fs2::FileExt;
use rusqlite::{Connection, OpenFlags};
use serde_json::{json, Value};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::{
    cell::RefCell,
    io::Write,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};
use zeroize::Zeroizing;
slint::include_modules!();
const EMPTY: &str = r#"{"version":3,"notes":[],"folders":[],"theme":"system","lang":"en"}"#;
const PAGE: usize = 100;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn ss(v: &str) -> SharedString {
    v.into()
}
fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}
fn text<'a>(v: &'a Value, k: &str) -> &'a str {
    v[k].as_str().unwrap_or("")
}
fn flag(v: &Value, k: &str) -> bool {
    v[k].as_bool().unwrap_or(false)
}
fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}
fn html(s: &str) -> String {
    s.split('\n')
        .map(|l| {
            format!(
                "<p>{}</p>",
                l.replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
                    .replace('"', "&quot;")
            )
        })
        .collect()
}
fn plain(s: &str) -> String {
    let r = regex::Regex::new(r"(?is)<(?:br\b[^>]*|/p|/div|/li|/h[1-6])>").unwrap();
    let s = r.replace_all(s, "\n");
    let s = regex::Regex::new(r"(?s)<[^>]*>")
        .unwrap()
        .replace_all(&s, "")
        .into_owned();
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .trim_end()
        .to_owned()
}
fn normalize(mut v: Value) -> Result<Value, String> {
    storage::validate(&v.to_string())?;
    if v["version"] == 1 {
        v["folders"] = json!([]);
        for n in v["notes"].as_array_mut().unwrap() {
            n["folderId"] = json!("");
            let old = text(n, "body");
            n["html"] = json!(if text(n, "kind") == "code" {
                format!("<pre>{}</pre>", html(old))
            } else {
                html(old)
            });
        }
    }
    v["version"] = json!(3);
    Ok(v)
}
fn atomic(path: &Path, data: &str) -> Result<(), String> {
    let mut f =
        tempfile::NamedTempFile::new_in(path.parent().ok_or("Invalid path")?).map_err(err)?;
    f.write_all(data.as_bytes()).map_err(err)?;
    f.as_file().sync_all().map_err(err)?;
    f.persist(path).map_err(err)?;
    Ok(())
}
fn open_store(root: &Path) -> Result<(Connection, Value), String> {
    std::fs::create_dir_all(root).map_err(err)?;
    let path = root.join("notes-native.sqlite3");
    let legacy = root.join("notes.sqlite3");
    let mut c = Connection::open(&path).map_err(err)?;
    c.busy_timeout(std::time::Duration::from_secs(5))
        .map_err(err)?;
    storage::init(&c)?;
    let existed = c
        .query_row("SELECT COUNT(*) FROM workspace WHERE id=1", [], |r| {
            r.get::<_, i64>(0)
        })
        .map_err(err)?
        > 0;
    let mut raw = storage::load(&c, EMPTY)?;
    if !existed && legacy.is_file() {
        let old =
            Connection::open_with_flags(legacy, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(err)?;
        raw = storage::load(&old, EMPTY)?;
    }
    let w = normalize(serde_json::from_str(&raw).map_err(err)?)?;
    if !existed {
        storage::save(&mut c, &w.to_string())?;
    }
    Ok((c, w))
}
struct State {
    root: PathBuf,
    c: Connection,
    w: Value,
    page: usize,
    folders: Vec<String>,
    pending: Option<(String, String)>,
    clipboard: Option<arboard::Clipboard>,
}
impl State {
    fn write(&mut self, next: Value) -> Result<(), String> {
        let backups = self.root.join("native-backups");
        if std::fs::create_dir_all(&backups).is_ok() {
            let day = chrono::Utc::now().format("%Y-%m-%d").to_string();
            let path = backups.join(format!("{day}.json"));
            if !path.exists() {
                let _ = atomic(&path, &self.w.to_string());
            }
            if let Ok(entries) = std::fs::read_dir(&backups) {
                let mut files = entries
                    .filter_map(Result::ok)
                    .map(|e| e.path())
                    .filter(|p| p.extension().and_then(|v| v.to_str()) == Some("json"))
                    .collect::<Vec<_>>();
                files.sort();
                let count = files.len().saturating_sub(7);
                for f in files.into_iter().take(count) {
                    let _ = std::fs::remove_file(f);
                }
            }
        }
        storage::save(&mut self.c, &next.to_string())?;
        self.w = next;
        Ok(())
    }
    fn index(&self, id: &str) -> Option<usize> {
        self.w["notes"]
            .as_array()?
            .iter()
            .position(|v| text(v, "id") == id)
    }
    fn clipboard(&mut self) -> Result<&mut arboard::Clipboard, String> {
        if self.clipboard.is_none() {
            self.clipboard = Some(arboard::Clipboard::new().map_err(err)?)
        }
        Ok(self.clipboard.as_mut().unwrap())
    }
}
fn list(ui: &AppWindow, s: &mut State) {
    let q = ui.get_query().to_lowercase();
    let view = ui.get_view();
    let folder = ui.get_folder();
    let mut notes = s.w["notes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|n| {
            let match_view = match view.as_str() {
                "trash" => flag(n, "deleted"),
                "archive" => !flag(n, "deleted") && flag(n, "archived"),
                "favorites" => !flag(n, "deleted") && !flag(n, "archived") && flag(n, "favorite"),
                "pinned" => !flag(n, "deleted") && !flag(n, "archived") && flag(n, "pinned"),
                _ => !flag(n, "deleted") && !flag(n, "archived"),
            };
            match_view
                && (folder.is_empty() || text(n, "folderId") == folder.as_str())
                && q.split_whitespace().all(|term| {
                    format!("{} {} {}", text(n, "title"), text(n, "body"), n["tags"])
                        .to_lowercase()
                        .contains(term)
                })
        })
        .collect::<Vec<_>>();
    notes.sort_by(|a, b| {
        flag(b, "pinned")
            .cmp(&flag(a, "pinned"))
            .then(text(b, "updated").cmp(text(a, "updated")))
    });
    let total = notes.len();
    s.page = s.page.min(total.saturating_sub(1) / PAGE);
    let offset = s.page * PAGE;
    ui.set_rows(model(
        notes
            .into_iter()
            .skip(offset)
            .take(PAGE)
            .map(|n| NoteRow {
                id: ss(text(n, "id")),
                title: ss(if text(n, "title").is_empty() {
                    "Untitled"
                } else {
                    text(n, "title")
                }),
                subtitle: text(n, "body")
                    .replace('\n', " ")
                    .chars()
                    .take(100)
                    .collect::<String>()
                    .into(),
                marked: flag(n, "favorite"),
            })
            .collect(),
    ));
    ui.set_count(
        format!(
            "{}–{} / {}",
            if total == 0 { 0 } else { offset + 1 },
            (offset + PAGE).min(total),
            total
        )
        .into(),
    );
    ui.set_previous(s.page > 0);
    ui.set_next(offset + PAGE < total);
    let f = s.w["folders"].as_array().unwrap();
    s.folders = vec!["".into()];
    let mut names = vec![ss(if ui.get_es() {
        "Sin carpeta"
    } else {
        "No folder"
    })];
    let mut rows = vec![];
    for v in f {
        let id = text(v, "id").to_owned();
        s.folders.push(id.clone());
        names.push(ss(text(v, "name")));
        rows.push(FolderRow {
            id: id.into(),
            title: ss(text(v, "name")),
        });
    }
    ui.set_folders(model(rows));
    ui.set_folder_labels(model(names));
}
fn select(ui: &AppWindow, s: &State, id: &str) {
    ui.set_selected(ss(id));
    ui.set_dirty(false);
    ui.set_html_mode(false);
    ui.set_has_image(false);
    ui.set_preview_image(slint::Image::default());
    if let Some(i) = s.index(id) {
        let n = &s.w["notes"][i];
        let body = text(n, "body");
        let markup = text(n, "html");
        ui.set_note_title(ss(text(n, "title")));
        ui.set_note_body(ss(body));
        ui.set_note_html(ss(markup));
        ui.set_rich(!markup.is_empty() && markup != html(body));
        ui.set_tags(
            n["tags"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default()
                .into(),
        );
        ui.set_due(ss(text(n, "due")));
        ui.set_pinned(flag(n, "pinned"));
        ui.set_favorite(flag(n, "favorite"));
        ui.set_archived(flag(n, "archived"));
        ui.set_deleted(flag(n, "deleted"));
        ui.set_folder_index(
            s.folders
                .iter()
                .position(|f| f == text(n, "folderId"))
                .unwrap_or(0) as i32,
        );
        let r = regex::Regex::new(r#"data:image/(?:png|jpeg|webp|gif);base64,([A-Za-z0-9+/=]+)"#)
            .unwrap();
        if let Some(c) = r.captures(markup) {
            if let Ok(bytes) = STANDARD.decode(&c[1]) {
                if let Ok(img) = image::load_from_memory(&bytes) {
                    let img = img.thumbnail(700, 300).to_rgba8();
                    ui.set_preview_image(slint::Image::from_rgba8(
                        slint::SharedPixelBuffer::clone_from_slice(
                            img.as_raw(),
                            img.width(),
                            img.height(),
                        ),
                    ));
                    ui.set_has_image(true);
                }
            }
        }
    }
}
fn save_note(ui: &AppWindow, s: &mut State) -> Result<(), String> {
    if !ui.get_dirty() {
        return Ok(());
    }
    let i = s
        .index(ui.get_selected().as_str())
        .ok_or("Note not selected")?;
    let mut w = s.w.clone();
    let n = &mut w["notes"][i];
    if flag(n, "deleted") {
        return Err("Note is in trash".into());
    }
    let old = n.clone();
    let body = ui.get_note_body().to_string();
    let markup = if ui.get_rich() {
        ui.get_note_html().to_string()
    } else {
        html(&body)
    };
    let new_body = if ui.get_rich() && markup != text(&old, "html") {
        plain(&markup)
    } else {
        body
    };
    if text(&old, "html") != markup || text(&old, "title") != ui.get_note_title().as_str() {
        let mut history = old["history"].as_array().cloned().unwrap_or_default();
        if text(&old, "html").len() + text(&old, "body").len() < 65536 {
            history.insert(
                0,
                json!({"title":old["title"],"body":old["body"],"html":old["html"],"at":now()}),
            );
            history.truncate(5);
            n["history"] = json!(history);
        }
    }
    n["title"] = json!(ui.get_note_title().as_str());
    n["body"] = json!(new_body);
    n["html"] = json!(markup);
    n["tags"] = json!(ui
        .get_tags()
        .split(',')
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .take(30)
        .collect::<Vec<_>>());
    n["due"] = json!(ui.get_due().as_str());
    n["folderId"] = json!(s
        .folders
        .get(ui.get_folder_index().max(0) as usize)
        .map(String::as_str)
        .unwrap_or(""));
    n["pinned"] = json!(ui.get_pinned());
    n["favorite"] = json!(ui.get_favorite());
    n["updated"] = json!(now());
    s.write(w)?;
    ui.set_dirty(false);
    list(ui, s);
    select(ui, s, ui.get_selected().as_str());
    Ok(())
}
fn new_note(ui: &AppWindow, s: &mut State, body: &str, img: Option<&str>) -> Result<(), String> {
    save_note(ui, s)?;
    let id = uuid::Uuid::new_v4().to_string();
    let content = if let Some(img) = img {
        let (_, data) = img.split_once(',').ok_or("Invalid image")?;
        let bytes = STANDARD.decode(data).map_err(err)?;
        let image = image::load_from_memory(&bytes)
            .map_err(err)?
            .thumbnail(1200, 1200);
        let mut out = std::io::Cursor::new(Vec::new());
        image
            .write_to(&mut out, image::ImageFormat::Png)
            .map_err(err)?;
        if out.get_ref().len() > 2_000_000 {
            return Err("Image too large".into());
        }
        format!(
            "{}<p><img src=\"data:image/png;base64,{}\" alt=\"Screenshot\"></p>",
            html(body),
            STANDARD.encode(out.into_inner())
        )
    } else {
        html(body)
    };
    let mut w = s.w.clone();
    w["notes"].as_array_mut().unwrap().insert(0,json!({"id":id,"title":if img.is_some(){"Screenshot"}else{""},"body":body,"html":content,"folderId":ui.get_folder().as_str(),"tags":[],"pinned":false,"favorite":false,"archived":false,"deleted":false,"due":"","created":now(),"updated":now(),"color":"","history":[]}));
    s.write(w)?;
    ui.set_view("all".into());
    ui.set_query("".into());
    ui.set_panel("notes".into());
    s.page = 0;
    list(ui, s);
    select(ui, s, &id);
    Ok(())
}
fn dispatch(
    ui: &AppWindow,
    s: &mut State,
    cmd: &str,
    arg: &str,
    confirmed: bool,
) -> Result<(), String> {
    if !ui.get_ready() || ui.get_busy() {
        return Ok(());
    }
    if cmd == "cancel" {
        s.pending = None;
        ui.set_confirming(false);
        return Ok(());
    }
    if cmd == "confirm" {
        ui.set_confirming(false);
        if let Some((c, a)) = s.pending.take() {
            return dispatch(ui, s, &c, &a, true);
        }
        return Ok(());
    }
    if matches!(cmd, "delete" | "import") && !confirmed {
        s.pending = Some((cmd.into(), arg.into()));
        ui.set_confirm_text(ss(if cmd == "delete" {
            "Delete this note permanently?"
        } else {
            "Replace native workspace with the imported backup? Export a backup first."
        }));
        ui.set_confirming(true);
        return Ok(());
    }
    if cmd != "search" && cmd != "save" {
        save_note(ui, s)?;
    }
    match cmd {
        "save" => save_note(ui, s)?,
        "new" => new_note(ui, s, "", None)?,
        "clipboard" => {
            let v = s.clipboard()?.get_text().map_err(err)?;
            new_note(ui, s, &v, None)?;
        }
        "select" => select(ui, s, arg),
        "search" => {
            s.page = 0;
            list(ui, s);
        }
        "view" => {
            ui.set_panel("notes".into());
            ui.set_view(ss(arg));
            ui.set_folder("".into());
            s.page = 0;
            list(ui, s);
        }
        "folder" => {
            ui.set_panel("notes".into());
            ui.set_view("all".into());
            ui.set_folder(ss(arg));
            s.page = 0;
            list(ui, s);
        }
        "folder-new" | "folder-rename" => {
            let mut w = s.w.clone();
            let name = ui.get_folder_name().trim().to_owned();
            if name.is_empty() {
                return Ok(());
            }
            if cmd == "folder-new" {
                w["folders"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"id":uuid::Uuid::new_v4().to_string(),"name":name,"parentId":""}));
            } else if let Some(f) = w["folders"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|f| text(f, "id") == ui.get_folder().as_str())
            {
                f["name"] = json!(name);
            }
            s.write(w)?;
            ui.set_folder_name("".into());
            list(ui, s);
        }
        "page" => {
            s.page = if arg == "prev" {
                s.page.saturating_sub(1)
            } else {
                s.page + 1
            };
            list(ui, s);
        }
        "settings" => ui.set_panel("settings".into()),
        "theme" | "language" => {
            let mut w = s.w.clone();
            if cmd == "theme" {
                ui.set_dark(!ui.get_dark());
                w["theme"] = json!(if ui.get_dark() { "dark" } else { "light" });
            } else {
                ui.set_es(!ui.get_es());
                w["lang"] = json!(if ui.get_es() { "es" } else { "en" });
            }
            s.write(w)?;
            list(ui, s);
        }
        "archive" | "trash" | "delete" => {
            let i = s
                .index(ui.get_selected().as_str())
                .ok_or("Note not selected")?;
            let mut w = s.w.clone();
            if cmd == "delete" {
                if !flag(&w["notes"][i], "deleted") {
                    return Err("Move note to trash first".into());
                }
                w["notes"].as_array_mut().unwrap().remove(i);
            } else {
                let k = if cmd == "archive" {
                    "archived"
                } else {
                    "deleted"
                };
                w["notes"][i][k] = json!(!flag(&w["notes"][i], k));
            }
            s.write(w)?;
            select(ui, s, "");
            list(ui, s);
        }
        "copy" => {
            let data = format!("{}\n\n{}", ui.get_note_title(), ui.get_note_body());
            s.clipboard()?.set_text(data).map_err(err)?;
        }
        "export" => {
            let raw = s.w.to_string();
            let pw = Zeroizing::new(ui.get_backup_password().to_string());
            let data = if arg == "encrypted" {
                crypto::encrypt(&raw, &pw)?
            } else {
                raw
            };
            if let Some(p) = rfd::FileDialog::new()
                .set_file_name(if arg == "encrypted" {
                    "DadoNotes.dadonotes"
                } else {
                    "DadoNotes.json"
                })
                .save_file()
            {
                atomic(&p, &data)?;
            }
            ui.set_backup_password("".into());
        }
        "import" => {
            if let Some(p) = rfd::FileDialog::new()
                .add_filter("DadoNotes", &["json", "dadonotes"])
                .pick_file()
            {
                if std::fs::metadata(&p).map_err(err)?.len() > storage::MAX_ENVELOPE as u64 {
                    return Err("Backup too large".into());
                }
                let raw = std::fs::read_to_string(p).map_err(err)?;
                let pw = Zeroizing::new(ui.get_backup_password().to_string());
                let data = if serde_json::from_str::<Value>(&raw)
                    .ok()
                    .is_some_and(|v| v.get("format").is_some())
                {
                    crypto::decrypt(&raw, &pw)?
                } else {
                    raw
                };
                let next = normalize(serde_json::from_str(&data).map_err(err)?)?;
                atomic(&s.root.join("pre-import-backup.json"), &s.w.to_string())?;
                s.write(next)?;
                select(ui, s, "");
                list(ui, s);
            }
            ui.set_backup_password("".into());
        }
        "attachment" => {
            if let Some(p) = rfd::FileDialog::new()
                .add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif"])
                .pick_file()
            {
                let img = image::open(p).map_err(err)?.thumbnail(1200, 1200);
                let mut bytes = std::io::Cursor::new(Vec::new());
                img.write_to(&mut bytes, image::ImageFormat::Png)
                    .map_err(err)?;
                if bytes.get_ref().len() > 2_000_000 {
                    return Err("Image too large".into());
                }
                let i = s.index(ui.get_selected().as_str()).ok_or("Select a note")?;
                let mut w = s.w.clone();
                let markup = format!(
                    "{}<p><img src=\"data:image/png;base64,{}\" alt=\"Image\"></p>",
                    text(&w["notes"][i], "html"),
                    STANDARD.encode(bytes.into_inner())
                );
                w["notes"][i]["html"] = json!(markup);
                s.write(w)?;
                select(ui, s, ui.get_selected().as_str());
            }
        }
        _ => {}
    }
    ui.set_status(ss(if ui.get_es() { "Listo" } else { "Ready" }));
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("software".into())
        .select()?;
    let ui = AppWindow::new()?;
    ui.set_version(env!("CARGO_PKG_VERSION").into());
    let root = dirs::data_dir()
        .ok_or("No data dir")?
        .join("com.dado.notes");
    std::fs::create_dir_all(&root)?;
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(root.join("native.lock"))?;
    lock.try_lock_exclusive()
        .map_err(|_| "DadoNotes is already running")?;
    let (c, w) = open_store(&root)?;
    ui.set_es(
        text(&w, "lang") == "es"
            || (text(&w, "lang") == "en"
                && std::env::var("LANG").unwrap_or_default().starts_with("es")),
    );
    ui.set_dark(text(&w, "theme") != "light");
    let state = Rc::new(RefCell::new(State {
        root: root.clone(),
        c,
        w,
        page: 0,
        folders: vec![],
        pending: None,
        clipboard: None,
    }));
    list(&ui, &mut state.borrow_mut());
    ui.set_ready(true);
    let rt = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()?,
    );
    suite_native::attach(&ui, rt.clone(), root, "DadoNotes", 1);
    let weak = ui.as_weak();
    let s = state.clone();
    ui.on_command(move |cmd, arg| {
        if let Some(ui) = weak.upgrade() {
            if cmd == "show" {
                let _ = ui.show();
                use slint::winit_030::WinitWindowAccessor;
                let _ = ui.window().with_winit_window(|w| {
                    w.set_minimized(false);
                    w.focus_window();
                });
                return;
            }
            if cmd == "quit" {
                if ui.get_busy() {
                    return;
                }
                match save_note(&ui, &mut s.borrow_mut()) {
                    Ok(()) => {
                        let _ = slint::quit_event_loop();
                    }
                    Err(e) => ui.set_status(e.into()),
                };
                return;
            }
            if cmd == "capture" {
                if let Err(e) = save_note(&ui, &mut s.borrow_mut()) {
                    ui.set_status(e.into());
                    return;
                }
                ui.set_busy(true);
                use slint::winit_030::WinitWindowAccessor;
                let _ = ui.window().with_winit_window(|w| w.set_minimized(true));
                let weak = ui.as_weak();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(350));
                    let result = capture::capture_native();
                    let _ = weak.upgrade_in_event_loop(move |ui| {
                        use slint::winit_030::WinitWindowAccessor;
                        let _ = ui.window().with_winit_window(|w| {
                            w.set_minimized(false);
                            w.focus_window();
                        });
                        ui.set_busy(false);
                        match result {
                            Ok(Some(data)) => ui.invoke_command("captured".into(), data.into()),
                            Ok(None) => {}
                            Err(e) => ui.set_status(e.into()),
                        }
                    });
                });
                return;
            }
            let result = if cmd == "captured" {
                new_note(&ui, &mut s.borrow_mut(), "", Some(arg.as_str()))
            } else {
                dispatch(&ui, &mut s.borrow_mut(), cmd.as_str(), arg.as_str(), false)
            };
            if let Err(e) = result {
                ui.set_status(e.into());
            }
        }
    });
    let weak = ui.as_weak();
    let s = state.clone();
    ui.window().on_close_requested(move || {
        if let Some(ui) = weak.upgrade() {
            if ui.get_busy() {
                return slint::CloseRequestResponse::KeepWindowShown;
            }
            if let Err(e) = save_note(&ui, &mut s.borrow_mut()) {
                ui.set_status(e.into());
                return slint::CloseRequestResponse::KeepWindowShown;
            }
        }
        slint::CloseRequestResponse::HideWindow
    });
    let tray =
        if !cfg!(target_os = "linux") || std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some() {
            DadoTray::new().ok()
        } else {
            None
        };
    if let Some(t) = &tray {
        let weak = ui.as_weak();
        t.on_action(move |a| {
            if let Some(ui) = weak.upgrade() {
                ui.invoke_command("show".into(), "".into());
                if a != "show" {
                    ui.invoke_command(a, "".into());
                }
            }
        });
    }
    use global_hotkey::{
        hotkey::{Code, HotKey, Modifiers},
        GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    };
    let manager = GlobalHotKeyManager::new().ok();
    let mut hotkeys = std::collections::HashMap::new();
    if let Some(m) = &manager {
        for (key, cmd) in [
            (Code::KeyC, "new"),
            (Code::KeyV, "clipboard"),
            (Code::KeyX, "copy"),
            (Code::KeyN, "show"),
            (Code::KeyS, "capture"),
        ] {
            let h = HotKey::new(
                Some(
                    (if cfg!(target_os = "macos") {
                        Modifiers::SUPER
                    } else {
                        Modifiers::CONTROL
                    }) | Modifiers::ALT,
                ),
                key,
            );
            if m.register(h).is_ok() {
                hotkeys.insert(h.id(), cmd);
            }
        }
    }
    let weak = ui.as_weak();
    GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
        if e.state == HotKeyState::Pressed {
            if let Some(&cmd) = hotkeys.get(&e.id) {
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    if cmd != "copy" && cmd != "capture" {
                        ui.invoke_command("show".into(), "".into());
                    }
                    if cmd != "show" {
                        ui.invoke_command(cmd.into(), "".into());
                    }
                });
            }
        }
    }));
    ui.run()?;
    drop(manager);
    drop(tray);
    drop(lock);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_html_on_migration() {
        let v = json!({"version":3,"folders":[],"notes":[{"id":"a","body":"Hi","html":"<p><b>Hi</b></p>"}]});
        assert_eq!(normalize(v.clone()).unwrap(), v);
    }
    #[test]
    fn text_is_escaped() {
        assert_eq!(html("<test>"), "<p>&lt;test&gt;</p>");
    }
}

#[cfg(test)]
mod ui_preview;
#[cfg(test)]
mod migration_tests {
    use super::*;
    #[test]
    fn legacy_db_is_copied_not_changed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.sqlite3");
        let mut old = Connection::open(&path).unwrap();
        storage::init(&old).unwrap();
        let v = json!({"version":3,"notes":[{"id":"a","title":"Fictional","body":"hello","html":"<p><b>hello</b></p>"}],"folders":[],"theme":"dark","lang":"es"});
        storage::save(&mut old, &v.to_string()).unwrap();
        let (mut native, w) = open_store(dir.path()).unwrap();
        assert_eq!(w, v);
        let mut next = w.clone();
        next["notes"][0]["title"] = json!("Changed");
        storage::save(&mut native, &next.to_string()).unwrap();
        let original: Value = serde_json::from_str(&storage::load(&old, EMPTY).unwrap()).unwrap();
        assert_eq!(original, v);
    }
}
