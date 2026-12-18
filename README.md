# DadoNotes 0.6.0 preview

Local-first notes in the Dado suite. Windows x64, macOS Apple Silicon/Intel and Linux x64 (DEB/AppImage). Builds are unsigned previews; keep OS protections enabled.

- Unified rich-text editor, tasks with a small drag grip (or arrow keys focused on the grip), images, folders and subfolders, favorites, batch selection, undo, local encrypted export and import.
- Virtualized list and card layout, cached accent-insensitive search, color picker and swatches, configurable toolbar labels and native tooltips.
- Twelve interface language options matching DadoDatabase: English, Spanish, Portuguese, French, German, Simplified Chinese, Hindi, Arabic, Russian, Japanese, Indonesian and Bengali. Some secondary messages and OS dialogs fall back to English.
- Region screenshot: Linux uses the XDG Desktop Portal on Wayland (where supported), or installed desktop capture utilities, macOS uses screencapture (grant Screen Recording permission), Windows uses a native PowerShell/WinForms selection overlay. The app restores its window even on capture failure. If unavailable, use your OS screenshot shortcut and paste the image. Wayland global shortcuts and native capture vary by compositor. Real desktop testing is required.
- SQLite local storage and rotating local snapshots; optional encrypted export. Google Drive is not enabled in the current local-only architecture.

- Localized startup welcome with update status, tips, optional display on startup, and a manual update dialog that can be dismissed independently from Help.
- Meeting, daily planning and checklist templates; title/date/modified/due-date sorting; word and task counts; search restricted to the current view.
- Import multiple TXT/Markdown files and export individual notes as TXT or Markdown. Markdown export is a best-effort conversion of rich text; exports are plaintext.
- Local note checkpoints: up to five recent versions for small notes (64 KiB maximum per checkpoint), with manual restore, save and clear actions. Revisions are included in local workspace data and backups, not independently encrypted.

## Downloads

The workflow publishes the six installers and SHA256SUMS.txt only after all build jobs succeed. [Releases](https://github.com/LuisSantiago/DadoNotes/releases). Private repository access required.

## Build

Node 22, Rust stable, Tauri 2 and platform build dependencies. `npm install`, `npm test`, `npm run build`, `npm run tauri -- build`. See the GitHub Actions matrix.
