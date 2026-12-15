# Privacy

DadoNotes requires no account to use local notes. Notes and preferences are stored locally in SQLite, not encrypted at rest by the app. No telemetry or analytics are sent. Optional Google Drive backup transmits authenticated ciphertext and generic backup metadata using Google OAuth, as described in backup.md. OAuth tokens remain in memory; the passphrase is not stored. Feedback links open GitHub only when chosen; do not attach private notes or credentials.
The optional Dado support form sends the report text, optional reply email, application ID/version, OS/architecture and interface language to the existing Dado API only on explicit submission. It does not collect note content automatically. Builds without a configured application ID disable this submission.
