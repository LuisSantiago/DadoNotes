# Backup and recovery

1. Open Settings → Encrypted backup. Set a unique passphrase of at least 12 characters; a longer randomly generated passphrase is recommended.
2. Export a local .dadonotes file and keep it somewhere safe. The passphrase cannot be recovered.
3. For Google Drive, create a Google Cloud project, enable Google Drive API, configure the OAuth consent screen and create a Desktop app OAuth client. If the project is in testing, add your account as a test user.
4. Enter the Desktop client ID and secret in DadoNotes. Authorize in the system browser. The app binds a random loopback port on 127.0.0.1, uses PKCE S256 and validates state. The scope is drive.file, not full Drive access. The access token is kept in memory only; reconnect on expiration. Do not share the client secret or access token.
5. Press Back up to Google Drive. Each upload creates an independent timestamped-by-Drive snapshot. To recover, connect using the same Google account and OAuth client, enter the original passphrase and choose Restore latest backup. Confirm replacing local data. Export a current local backup first.
6. Revoke authorization in Google account settings if desired. Disconnect only clears the in-memory token; it does not delete cloud files or revoke access.

## Format

Version 1: JSON envelope with AES-256-GCM authenticated ciphertext, a fresh 16-byte random salt, 12-byte random nonce and Argon2id key derivation (64 MiB, 3 iterations, parallelism 1, 32-byte output). Base64 is transport encoding, not encryption. The password and derived key are never sent to Google. The local database is plaintext SQLite in the Tauri app data directory; use OS disk encryption for local protection. Clipboard contents may be visible to the OS or other apps. No live sync, automatic backup, attachments, or account recovery in v0.1.0. OAuth and platform installers require real-device validation before a stable release.
