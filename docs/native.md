# DadoNotes native preview 0.7.1

This is an experimental Rust/Slint desktop build. The default pipeline builds Windows x64, Linux x64, macOS aarch64 and macOS x86_64. The legacy application remains available separately with its existing version and downloads.

Native notes, folders, favorites, pinning, archive and trash; editing, clipboard, images, OS capture, JSON and encrypted backups. Rich HTML is retained verbatim; structured rich-text editing, drag-and-drop, full localization and the older productivity tools are not yet at feature parity.

## Existing data

Close the legacy application and export a backup before evaluating the preview. At first startup the native app reads `notes.sqlite3` and copies its workspace into `notes-native.sqlite3` inside the same application data directory. It does not replace the original database. Changes made in the native workspace do not automatically synchronize back to the legacy application.

## Images and captures

Ctrl+F (Command+F on macOS) focuses search. Ctrl+Alt+S (Command+Option+S on macOS) starts a region capture. On Windows the region selector works on a single snapshot of the virtual desktop and does not start PowerShell. Drag to select; Escape or right click cancels. Encoding and image previews are processed off the UI thread; selection is limited to 64 million desktop pixels. On macOS and Linux the system capture facilities remain in use.

Click a note image or **Expand** for the image viewer. Fit, 100%, zoom up to 300%, scrolling and previous/next controls are available. Attachments are stored with up to 4096 pixels per side, within the existing 2 MB per-image limit. PNG is preferred; opaque photographs may use high-quality JPEG if needed, or dimensions may be reduced for very detailed images. Transparency is retained. Existing notes are not rewritten.

Actual capture latency, multi-monitor/DPI behavior and RAM usage must be measured on a Windows machine; the selector has been cross-compiled but interactive performance has not yet been benchmarked.

## Common welcome, updates and support

The identical files `native/ui/theme.slint`, `native/ui/suite.slint` and `native/src/suite_native.rs` are maintained together across DadoPass, DadoNotes and DadoDatabase. Theme tokens select green, blue or coral without changing layout and control behavior.

The native client retrieves `https://dadoapi.in.com.es//api/records/v1/application_releases?limit=20`. Its complete lookup has a five-second deadline, bounded pagination and a platform-specific SemVer comparison. Only published records for the correct application ID and compatible native assets from the corresponding official GitHub release repository are accepted. For native releases use filenames containing `_native_` and the existing per-platform URL fields (Windows ZIP, Linux DEB, macOS DMG). The Store manages MSIX updates. The download button opens the verified repository URL in the system browser; the app does not download and execute installers automatically or send workspace information.

Build:
```sh
cargo test --locked --manifest-path native/Cargo.toml
cargo run --locked --manifest-path native/Cargo.toml
```

The Windows MSIX uses configurable Partner Center variables; without identity values it is only a test package and is not Store-ready. Existing public releases are not replaced by preview artifacts.

## Native screenshots (fictional data)

[Light](screenshots/native-light.png) · [Dark](screenshots/native-dark.png) · [Welcome](screenshots/native-welcome.png) · [Image preview](screenshots/native-image-preview.png) · [Image viewer](screenshots/native-image-viewer.png)
