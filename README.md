# DadoNotes
Local-first rich notes for Linux, part of the Dado suite.

[Linux DEB](https://github.com/LuisSantiago/DadoNotes/releases/download/v0.4.0-preview/DadoNotes_0.4.0_amd64.deb) · [Linux AppImage](https://github.com/LuisSantiago/DadoNotes/releases/download/v0.4.0-preview/DadoNotes_0.4.0_amd64.AppImage) · [Releases](https://github.com/LuisSantiago/DadoNotes/releases)

## Features
- Rich text, tasks, code blocks, pasted and dropped images, nested folders, tags, pins, favorites and trash.
- Ctrl-click selects multiple notes; Shift-click selects a range. Drag selection into a folder or root. Batch move, duplicate, delete, restore and undo.
- Global search, recent notes, concentration mode, autosave and local SQLite image deduplication.
- Local JSON and encrypted backups with native file dialogs and folder hierarchy preservation. Import merges copies into the chosen destination.
- Tray menu **Capture screen region** or Ctrl+Alt+S creates a note from a selected region. Escape cancels the native selection. Depending on the desktop, install gnome-screenshot, spectacle, xfce4-screenshooter, grim + slurp (wlroots Wayland), or ImageMagick import (X11). GNOME/KDE Wayland capture and global shortcut support depend on the compositor and installed utilities.
- Existing shortcut mapping: Ctrl+Alt+C new, Ctrl+Alt+V clipboard, Ctrl+Alt+X copy, Ctrl+Alt+N show; F1 help.

## Build
Linux x86_64 only in CI. Install the Tauri Linux prerequisites from the workflow, run npm install, npm run tauri -- icon app-icon.svg, npm test and npm run tauri -- build --bundles deb,appimage. Preview artifacts are unsigned. No Google Drive account or OAuth setup is required.

[Local backup guide](docs/backup.md) · [Privacy](docs/privacy.md)

Automatic local snapshots keep the last seven daily backups in the application data directory. They are plaintext; use the encrypted export for portable private backups.
