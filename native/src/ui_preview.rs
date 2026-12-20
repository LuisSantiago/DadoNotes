//! Headless native software-rendering smoke test using only fictional data.
//! Set DADO_RENDER_PREVIEW_DIR to export PNGs for visual review.
use crate::*;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, PlatformError, WindowAdapter};
use slint::{ComponentHandle, ModelRc, PhysicalSize, Rgb8Pixel, SharedString, VecModel};
use std::rc::Rc;

struct PreviewPlatform(Rc<MinimalSoftwareWindow>);
impl Platform for PreviewPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.0.clone())
    }
}
fn render(window: &MinimalSoftwareWindow, name: &str, width: u32, height: u32) {
    window.set_size(PhysicalSize::new(width, height));
    window.request_redraw();
    let mut buffer = vec![Rgb8Pixel::default(); (width * height) as usize];
    assert!(window.draw_if_needed(|renderer| {
        renderer.render(&mut buffer, width as usize);
    }));
    assert!(
        buffer.iter().any(|pixel| *pixel != buffer[0]),
        "{name}: blank frame"
    );
    if let Some(dir) = std::env::var_os("DADO_RENDER_PREVIEW_DIR") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir).unwrap();
        let pixels: Vec<u8> = buffer.into_iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        image::save_buffer(
            dir.join(format!("{name}.png")),
            &pixels,
            width,
            height,
            image::ColorType::Rgb8,
        )
        .unwrap();
    }
}

#[test]
fn renders_native_screens() {
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(PreviewPlatform(window.clone()))).unwrap();
    let ui = AppWindow::new().unwrap();
    ui.set_es(true);
    ui.set_dark(false);
    ui.set_version(env!("CARGO_PKG_VERSION").into());
    ui.set_ready(true);
    ui.set_rows(model(vec![
        NoteRow {
            id: "1".into(),
            title: "Plan del proyecto".into(),
            subtitle: "Revisar el diseño de la aplicación".into(),
            marked: true,
        },
        NoteRow {
            id: "2".into(),
            title: "Ideas para el viernes".into(),
            subtitle: "Organizar las tareas pendientes".into(),
            marked: false,
        },
        NoteRow {
            id: "3".into(),
            title: "Documentación técnica".into(),
            subtitle: "Migración nativa a Rust y Slint".into(),
            marked: false,
        },
    ]));
    ui.set_folders(model(vec![
        FolderRow {
            id: "a".into(),
            title: "Trabajo".into(),
        },
        FolderRow {
            id: "b".into(),
            title: "Personal".into(),
        },
    ]));
    ui.set_folder_labels(model(vec![
        "Sin carpeta".into(),
        "Trabajo".into(),
        "Personal".into(),
    ]));
    ui.set_selected("1".into());
    ui.set_note_title("Plan del proyecto".into());
    ui.set_note_body("Objetivos de esta semana\n\n- Revisar el diseño\n- Comprobar la migración\n- Preparar las pruebas".into());
    ui.set_tags("proyecto, diseño".into());
    ui.set_due("2026-12-24".into());
    ui.set_favorite(true);
    ui.set_count("1–3 / 3".into());
    ui.set_status("Listo".into());
    ui.show().unwrap();
    render(&window, "notes-light", 1180, 760);
    ui.set_dark(true);
    render(&window, "notes-dark", 1180, 760);
    ui.set_suite_welcome(true);
    ui.set_suite_update("No hay paquetes nativos compatibles en el catálogo.".into());
    render(&window, "notes-welcome", 1180, 760);
    ui.hide().unwrap();
}
