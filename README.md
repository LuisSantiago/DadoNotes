<p align="center"><img src="app-icon.svg" width="120" alt="DadoNotes logo: a notebook inside a blue die"></p>
<h1 align="center">DadoNotes</h1>
<p align="center"><strong>Your thoughts. Without the fuss.</strong><br>Local-first, cross-platform notes and tasks, built with Rust and Tauri.</p>
<p align="center"><a href="https://github.com/LuisSantiago/DadoNotes/actions/workflows/build.yml"><img alt="Build status" src="https://github.com/LuisSantiago/DadoNotes/actions/workflows/build.yml/badge.svg"></a> <a href="https://github.com/LuisSantiago/DadoNotes/releases"><img alt="Release" src="https://img.shields.io/github/v/release/LuisSantiago/DadoNotes?style=flat-square&color=2563EB"></a> <a href="https://github.com/sponsors/LuisSantiago"><img alt="Sponsor" src="https://img.shields.io/badge/Buy%20me%20a%20coffee-Sponsor-2563EB?logo=githubsponsors"></a></p>

## Download

The new unsigned preview is published only after all build jobs succeed. This repository is currently private; downloads require access. The links below are expected assets, not a claim that the release already exists.

[![Windows MSI](https://img.shields.io/badge/Windows-MSI%20x64-2563EB?style=for-the-badge)](https://github.com/LuisSantiago/DadoNotes/releases/download/v0.3.0-preview/DadoNotes_0.3.0_x64_en-US.msi)
[![Windows portable](https://img.shields.io/badge/Windows-Portable%20ZIP-4E4E4D?style=for-the-badge)](https://github.com/LuisSantiago/DadoNotes/releases/download/v0.3.0-preview/DadoNotes_0.3.0_x64_portable.zip)
[![macOS ARM](https://img.shields.io/badge/macOS-Apple%20Silicon-2563EB?style=for-the-badge&logo=apple)](https://github.com/LuisSantiago/DadoNotes/releases/download/v0.3.0-preview/DadoNotes_0.3.0_aarch64.dmg)
[![macOS Intel](https://img.shields.io/badge/macOS-Intel-4E4E4D?style=for-the-badge&logo=apple)](https://github.com/LuisSantiago/DadoNotes/releases/download/v0.3.0-preview/DadoNotes_0.3.0_x64.dmg)
[![Linux AppImage](https://img.shields.io/badge/Linux-AppImage-2563EB?style=for-the-badge&logo=linux)](https://github.com/LuisSantiago/DadoNotes/releases/download/v0.3.0-preview/DadoNotes_0.3.0_amd64.AppImage)
[![Linux DEB](https://img.shields.io/badge/Linux-DEB-4E4E4D?style=for-the-badge&logo=linux)](https://github.com/LuisSantiago/DadoNotes/releases/download/v0.3.0-preview/DadoNotes_0.3.0_amd64.deb)

[SHA-256 checksums](https://github.com/LuisSantiago/DadoNotes/releases/download/v0.3.0-preview/SHA256SUMS.txt) · [Releases](https://github.com/LuisSantiago/DadoNotes/releases)

## Features

- One WYSIWYG editor for every note: headings, bold, italic, underlining, lists, interactive checklists, code blocks, quotes, dividers and links. Insert, paste or drop local images; no note types.
- Nested folders with creation, rename, move and safe removal; search, tags, pinning, due dates, archive and trash. Existing notes migrate automatically.
- Compact list or cards, dark/light/system themes, English and Spanish.
- SQLite local persistence, no required account or analytics.
- Tray menu, global capture and copy, single-instance desktop application.
- Passphrase-protected encrypted backup files, optional Google Drive upload and restore latest snapshot.
- Help, in-app Bugs / Features / Contact form using the Dado support API, GitHub fallback, and sponsor links.

### Keyboard shortcuts

| Windows / Linux | macOS | Action |
| --- | --- | --- |
| Ctrl + Alt + C | Cmd + Option + C | New note |
| Ctrl + Alt + V | Cmd + Option + V | Create from clipboard |
| Ctrl + Alt + X | Cmd + Option + X | Copy selected note |
| Ctrl + Alt + N | Cmd + Option + N | Show window |
| Ctrl + N | Cmd + N | New note in app |
| Ctrl + K | Cmd + K | Search |
| Ctrl + , | Cmd + , | Settings |
| F1 | F1 | Help |

Close the window to keep the tray running; choose Quit in the tray to exit. Global shortcut availability varies with Linux display server and other apps. This version targets desktop, not Android or iOS. Dates organize tasks; they do not schedule OS notifications.

Images are deduplicated and stored in a separate SQLite attachment table, with transactional updates and automatic removal of unused attachments. The serialized workspace is currently bounded to 96 MiB; images remain included in portable encrypted backup files.

## Google Drive

See [backup setup and recovery](docs/backup.md). Backups are encrypted locally with AES-256-GCM and Argon2id; Google receives only the encrypted envelope and file metadata. Local SQLite is not encrypted in this preview. One-click backup and restore after Google authorization, plus opt-in automatic encrypted backups every 15 minutes, hour or 6 hours during the active session. Not two-way synchronization. Never lose your passphrase.

## Dado support

Set the repository Actions variable `DADO_FEEDBACK_APP_ID` to the actual numeric DadoNotes ID from the TrailBase applications table. Never reuse DadoDatabase's ID. Builds without this value keep GitHub issue reporting available, but disable direct API submission. Reports are sent only on explicit submit; notes and credentials are not automatically attached.

## Release configuration for Google Drive

Set `DADO_GOOGLE_CLIENT_ID` as an Actions variable and `DADO_GOOGLE_CLIENT_SECRET` as an Actions secret for a Google Desktop OAuth client. These installed-app credentials are distributed in the binary and are not confidential credentials for a server. Enable the Google Drive API and configure the OAuth consent screen. Without these values, users can import their own Desktop OAuth JSON or enter credentials. Tokens stay in memory and refresh during the current session.

## Development

Use Node.js 22, stable Rust and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

    npm install
    npm run tauri -- icon app-icon.svg
    npm test
    npm run tauri -- dev

Run `npm run build` for frontend checks and `cargo test --manifest-path src-tauri/Cargo.toml` after generating icons for native tests. Build installers with `npm run tauri -- build`.

[Report a bug](https://github.com/LuisSantiago/DadoNotes/issues/new?template=bug_report.md) · [Request a feature](https://github.com/LuisSantiago/DadoNotes/issues/new?template=feature_request.md) · [Sponsor](https://github.com/sponsors/LuisSantiago)

Unsigned preview, no signed updater yet. Keep OS security protections enabled. Checksums prove integrity, not publisher identity.
