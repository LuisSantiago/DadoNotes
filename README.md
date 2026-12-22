<p align="center">
  <img src="app-icon.svg" width="120" alt="DadoNotes logo">
</p>

<h1 align="center">DadoNotes</h1>
<p align="center"><strong>Notes for the way you work.</strong><br>
A local-first notes app for Windows, macOS and Linux, built with Rust and Tauri.</p>

<p align="center">
  <a href="https://github.com/LuisSantiago/DadoNotes/releases/tag/v0.6.1-preview"><img alt="Published preview 0.6.1" src="https://img.shields.io/badge/Preview-v0.6.1-2474DD?style=flat-square&logo=github&logoColor=white"></a>
  <a href="https://github.com/LuisSantiago/DadoNotes/actions/workflows/build.yml"><img alt="Build status" src="https://github.com/LuisSantiago/DadoNotes/actions/workflows/build.yml/badge.svg"></a>
</p>

<p align="center">
  <a href="https://www.dadoestudio.com/"><img alt="Dado Estudio website" src="https://img.shields.io/badge/Dado-Estudio-2474DD?style=for-the-badge"></a>
  <a href="https://github.com/sponsors/LuisSantiago"><img alt="Buy me a coffee" src="https://img.shields.io/badge/Buy%20me%20a%20coffee-Sponsor-2474DD?style=for-the-badge&logo=githubsponsors&logoColor=white"></a>
</p>

## Native Slint development preview (0.7.1)

The native preview uses Rust, Slint and Cosmic Text on Windows x64, Linux x64 and macOS (Intel and Apple Silicon). It runs without a WebView. Use the two icons beside **New note** to capture a region or create a note from the clipboard.

Select a phrase and use **Text** for bold, italic, underline, strikethrough or highlighting. **Style** changes the font, size or color. **Paragraph** controls headings, quotes, lists, tasks, code, indentation and alignment. Use **Insert** for a link, a local image or a simple three-column table. Tab moves between cells.

Use Ctrl+B, Ctrl+I or Ctrl+U to format text, Ctrl+Z to undo and Ctrl+Shift+Z to redo. Ctrl+V imports supported clipboard styles. Ctrl+Shift+V pastes plain text. Ctrl+S saves the note. Existing screenshots stay attached. Imported HTML with unsupported formatting retains its separate source editor. Drag-and-drop and full localization remain pending in the native preview.

[Native build artifacts](https://github.com/LuisSantiago/DadoNotes/actions/workflows/build.yml) · [Native migration and update notes](docs/native.md). The existing legacy downloads are unchanged.

[![Made with Slint](docs/slint-attribution.png)](https://slint.dev/)

## Download

**Current published preview: v0.6.1.** The source code is publicly available on GitHub.

<p>
  <a href="https://github.com/LuisSantiago/DadoNotes/releases/download/v0.6.1-preview/DadoNotes_0.6.1_x64_en-US.msi"><img alt="Download Windows x64 MSI" src="https://img.shields.io/badge/Windows-MSI%20x64-2474DD?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0xIDFoMTB2MTBIMXpNMTMgMWgxMHYxMEgxM3pNMSAxM2gxMHYxMEgxek0xMyAxM2gxMHYxMEgxM3oiLz48L3N2Zz4%3D&logoColor=white"></a>
  <a href="https://github.com/LuisSantiago/DadoNotes/releases/download/v0.6.1-preview/DadoNotes_0.6.1_x64_portable.zip"><img alt="Download Windows x64 portable ZIP" src="https://img.shields.io/badge/Windows-Portable%20ZIP-4E4E4D?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0id2hpdGUiIGQ9Ik0xIDFoMTB2MTBIMXpNMTMgMWgxMHYxMEgxM3pNMSAxM2gxMHYxMEgxek0xMyAxM2gxMHYxMEgxM3oiLz48L3N2Zz4%3D&logoColor=white"></a>
</p>
<p>
  <a href="https://github.com/LuisSantiago/DadoNotes/releases/download/v0.6.1-preview/DadoNotes_0.6.1_aarch64.dmg"><img alt="Download macOS Apple Silicon DMG" src="https://img.shields.io/badge/macOS-Apple%20Silicon%20DMG-2474DD?style=for-the-badge&logo=apple&logoColor=white"></a>
  <a href="https://github.com/LuisSantiago/DadoNotes/releases/download/v0.6.1-preview/DadoNotes_0.6.1_x64.dmg"><img alt="Download macOS Intel DMG" src="https://img.shields.io/badge/macOS-Intel%20DMG-4E4E4D?style=for-the-badge&logo=apple&logoColor=white"></a>
</p>
<p>
  <a href="https://github.com/LuisSantiago/DadoNotes/releases/download/v0.6.1-preview/DadoNotes_0.6.1_amd64.AppImage"><img alt="Download Linux x64 AppImage" src="https://img.shields.io/badge/Linux-AppImage%20x64-2474DD?style=for-the-badge&logo=linux&logoColor=white"></a>
  <a href="https://github.com/LuisSantiago/DadoNotes/releases/download/v0.6.1-preview/DadoNotes_0.6.1_amd64.deb"><img alt="Download Linux x64 DEB" src="https://img.shields.io/badge/Linux-DEB%20x64-4E4E4D?style=for-the-badge&logo=linux&logoColor=white"></a>
</p>

[Verify SHA-256 checksums](https://github.com/LuisSantiago/DadoNotes/releases/download/v0.6.1-preview/SHA256SUMS.txt) · [Other versions and release notes](https://github.com/LuisSantiago/DadoNotes/releases)

This is an unsigned preview. Keep OS protections enabled. The features below describe the published preview unless marked otherwise.

## A workspace for notes, tasks and images

Write rich text, add a checklist or a code block, and paste or drop images into the same note. Use folders, favorites and search to organize your workspace without moving it to the cloud.

## Features

| Editor | Organization | Desktop tools |
| --- | --- | --- |
| Rich text, tasks, code and links | Folders, subfolders and favorites | System tray and global shortcuts |
| Paste, drop or attach images | Batch selection, move and undo | Region capture where supported |
| Compact task drag grip and keyboard reordering | Virtualized list and cards, accent-insensitive search | Local backups and optional encrypted export |
| Color picker, swatches and configurable toolbar labels | SQLite workspace | Twelve interface languages |

Languages: English, Spanish, Portuguese, French, German, Simplified Chinese, Hindi, Arabic, Russian, Japanese, Indonesian and Bengali. Some secondary messages and OS dialogs fall back to English.

## Getting started

1. Create a note and use the editor toolbar to add tasks, code or images. Focus a task's drag grip and use the arrow keys to reorder it without a mouse.
2. Organize notes into folders or use search to find them.
3. Use **Local backups** to import or export notes. Choose encrypted export when moving a copy to an external drive or shared location.

On Linux, region capture uses the XDG Desktop Portal on supported Wayland desktops or an installed capture tool. On macOS, grant Screen Recording permission. On Windows, the selection overlay uses Windows PowerShell and WinForms. If unavailable, press Win+Shift+S and paste the region into a note. Capture and global shortcuts depend on the desktop environment; if capture is unavailable, take a screenshot with your OS shortcut and paste it into a note.

## Backups and privacy

Notes and rotating snapshots are stored locally and are not encrypted at rest. Manual exports can be encrypted; Google Drive is not integrated. See the [local backup guide](docs/backup.md) for what each format includes.

## Build from source

Install Node.js 22, stable Rust and the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
npm install
npm run tauri -- icon app-icon.svg
npm run tauri -- dev
```

Run `npm test` and `npm run build` for frontend checks. Build installers with `npm run tauri -- build`. Platform setup and release packaging are defined in the [build workflow](.github/workflows/build.yml).

## Dado Suite

[DadoDatabase](https://github.com/LuisSantiago/DadoDatabase) · [DadoPass](https://github.com/LuisSantiago/DadoPass)

## Feedback and support

[Report an issue](https://github.com/LuisSantiago/DadoNotes/issues) (GitHub repository access required) · [Dado Estudio](https://www.dadoestudio.com/)

See [CHANGELOG.md](CHANGELOG.md) for version history.


### Windows Microsoft Store package

The Windows GitHub Actions build creates a separate unsigned MSIX artifact. See [Microsoft Store packaging and signing](docs/windows-store.md) for identity configuration, testing and submission.


## License

The application source code is available under the [MIT license](LICENSE). Third-party dependencies retain their respective licenses.
