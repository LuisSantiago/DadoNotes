# Changelog

## Unreleased

- Format selected text with the native editor, paste supported styles and insert links, local images and simple tables.
- Capture a region or create a note from the clipboard using the icons beside New note. Settings and action buttons now fit their labels.

## [0.7.1] Native development preview

- Faster Windows region capture using the system desktop directly; background image encoding and attachment loading.
- Larger note images, a dedicated image viewer with fit, original size, zoom and image navigation.
- Consistent welcome and support screen with donation, update check and product-specific tip.
- Ctrl+F / Cmd+F focuses search; rounded scroll rails and improved navigation.
- Folder cards now show item counts and the selected folder more clearly.

## [0.7.0] Native development preview

- Unified native Dado visual language, welcome, update catalogue and support.
- Native notes, folders, favorites, pinning, archive and trash; editing, clipboard, images, OS capture, JSON and encrypted backups. Rich HTML is retained verbatim; structured rich-text editing, drag-and-drop, full localization and the older productivity tools are not yet at feature parity.
- Windows x64 ZIP and configurable unsigned MSIX, Linux x64 DEB and tar.gz, macOS Intel and Apple Silicon DMG.
- No embedded browser in the native build; legacy workflow remains separate.

## [0.6.2] - 2026-12-19

- Unify the About window and voluntary bug, suggestion and contact forms; align each request with the TrailBase record schema.
- Build unsigned Windows MSIX packages with configurable Partner Center identity alongside existing installers.
- Coalesce workspace saves to avoid retaining obsolete snapshots.
- Correct the update-service URL and delegate updates to Microsoft Store for packaged installations.


## [0.6.1] - 2026-12-19

### Fixed
- Windows region capture uses a DPI-aware selection overlay and a reliably encoded PowerShell command. Escape or right-click cancels without creating a note. The Windows test suite exercises the same helper and verifies a crop without reading the desktop.
- The startup welcome uses the shared Dado Suite layout with the DadoNotes blue accent. The background check is bounded while it is visible; dismissed dialogs stay dismissed.

## [0.6.0]

- Optional localized startup welcome, tips and a separate manual update dialog.
- Meeting, daily planning and checklist templates; title/date/modified/due-date sorting; word and task counts; search within the current view.
- Import multiple TXT/Markdown files and export individual notes as TXT or Markdown. Rich-text conversion to Markdown is best-effort; these exports are plaintext.
- Restore, save or clear up to five local revisions per small note (64 KiB per checkpoint). Revisions are included in workspace data and backups, not independently encrypted.

## [0.5.0]

- Virtualized notes, quicker search, compact task drag controls and region capture on supported desktops.
- Local backup and import/export, with optional encryption for manual export.

See [GitHub Releases](https://github.com/LuisSantiago/DadoNotes/releases) for earlier releases.
