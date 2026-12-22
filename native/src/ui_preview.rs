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
    slint::platform::update_timers_and_animations();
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
            subtitle: "Revisar los manuales de usuario".into(),
            marked: false,
        },
    ]));
    ui.set_folders(model(vec![
        FolderRow {
            id: "a".into(),
            title: "Trabajo".into(),
            count: "2".into(),
        },
        FolderRow {
            id: "b".into(),
            title: "Personal".into(),
            count: "1".into(),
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
    editor::attach(&ui);
    editor::load(&ui, &ui.get_note_body(), &Default::default());
    ui.set_paper_width(480);
    ui.set_paper_height(190);
    let command = |op:&str, shift:bool| ui.invoke_editor_action(op.into(),"".into(),0,0,shift,false);
    command("end",true);
    assert!(command("bold",false));
    assert!(command("undo",false));
    assert!(command("redo",false));
    command("home",false);
    let (body,layout)=editor::read(&ui);
    assert!(editor::render(&body,&layout).unwrap().contains("<strong>"));
    assert_eq!(body,ui.get_note_body().as_str());
    ui.set_tags("proyecto, diseño".into());
    ui.set_tag_options(model(vec!["proyecto".into(),"diseño".into()]));
    ui.set_due("2026-12-24".into());
    ui.set_favorite(true);
    ui.set_count("1–3 / 3".into());
    ui.set_status("Listo".into());
    ui.show().unwrap();
    render(&window, "notes-narrow", 850, 560);
    render(&window, "notes-light", 1180, 760);
    {
        use slint::platform::{PointerEventButton, WindowEvent};
        let position = slint::LogicalPosition::new(760., 275.);
        for event in [
            WindowEvent::PointerPressed { position, button: PointerEventButton::Left },
            WindowEvent::PointerReleased { position, button: PointerEventButton::Left },
            WindowEvent::KeyPressed { text: "ñ".into() },
            WindowEvent::KeyReleased { text: "ñ".into() },
        ] { ui.window().dispatch_event(event); }
        assert_eq!(editor::read(&ui).0.len(),body.len()+2);
        command("undo",false);
        assert_eq!(editor::read(&ui).0,body);
    }

    // The global-in-window shortcut must focus the search field, not just toggle state.
    {
        use slint::platform::{Key, WindowEvent};
        ui.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Control.into(),
        });
        ui.window()
            .dispatch_event(WindowEvent::KeyPressed { text: "f".into() });
        ui.window()
            .dispatch_event(WindowEvent::KeyReleased { text: "f".into() });
        ui.window().dispatch_event(WindowEvent::KeyReleased {
            text: Key::Control.into(),
        });
        ui.window()
            .dispatch_event(WindowEvent::KeyPressed { text: "z".into() });
        assert_eq!(
            ui.get_query().as_str(),
            "z",
            "search shortcut did not focus the field"
        );
        ui.set_query("".into());
    }

    ui.set_panel("settings".into());
    render(&window,"notes-settings",850,560);
    ui.set_panel("notes".into());
    ui.set_dark(true);
    render(&window, "notes-dark", 1180, 760);
    // An attachment larger than the previous 1200px threshold.
    let pixels = image::RgbaImage::from_fn(1600, 900, |x, y| {
        let c = if x / 100 % 2 == y / 100 % 2 {
            [70, 130, 220, 255]
        } else {
            [215, 230, 245, 255]
        };
        image::Rgba(c)
    });
    let encoded =
        crate::capture::encode_attachment(image::DynamicImage::ImageRgba8(pixels)).unwrap();
    let markup = format!("<img src=\"{encoded}\"><img src=\"{encoded}\">");
    ui.set_note_html(markup.clone().into());
    crate::load_image(&ui, &markup, 0);
    assert_eq!(ui.get_image_count(), 2);
    assert_eq!(ui.get_image_width(), 1600);
    render(&window, "notes-inline-image", 1180, 760);
    ui.set_image_open(true);
    render(&window, "notes-image-viewer", 1180, 760);
    ui.set_image_zoom(1.0);
    render(&window, "notes-image-original", 1180, 760);
    ui.set_image_open(false);
    ui.set_has_image(false);
    ui.set_suite_welcome(true);
    ui.set_suite_update("No hay paquetes nativos compatibles en el catálogo.".into());
    render(&window, "notes-welcome", 1180, 760);
    render(&window, "notes-welcome-compact", 850, 560);
    ui.hide().unwrap();
}
