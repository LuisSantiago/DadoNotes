# Privacy
DadoNotes stores notes and images locally in SQLite. Local JSON backups are plaintext; optional encrypted backups use AES-256-GCM and Argon2id. Screen capture is explicitly initiated and uses the installed desktop capture utility. The temporary capture is removed after reading. No cloud synchronization is performed. Feedback is an optional user-initiated network operation.

## Update checks

The app checks the public Dado application release catalogue via HTTPS. The request sends no note, vault, database, device identifier, or account data; the server can see ordinary connection metadata such as an IP address. Version and platform matching happens locally. Update downloads open the official application release in the browser only after the user chooses Download. Feedback remains voluntary.
