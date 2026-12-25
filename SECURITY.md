# Security & Privacy Policy

SwipeSort is designed around a strict, verifiable privacy and media-safety boundary:

- **No network access:** No `INTERNET` permission and no telemetry or cloud SDKs.
- **Scoped media access:** Only requests `READ_EXTERNAL_STORAGE` (max SDK 32), `READ_MEDIA_IMAGES`, `READ_MEDIA_VIDEO`, and `READ_MEDIA_VISUAL_USER_SELECTED`.
- **No permanent deletion:** Only uses `MediaStore.createTrashRequest` (confirmed by Android's system dialog) and never `createDeleteRequest`.
- **Backup-excluded private state:** Sorting history lives in private app storage with `android:allowBackup="false"`.
- **Automated enforcement:** [`verify.py`](verify.py) checks the packaged APK on every CI run for exact permissions, API bounds, native symbol exports, 16 KB ELF alignment, and absence of `createDeleteRequest`.

## Reporting a Vulnerability

If you discover a security issue, unintended file-mutation path, or permission bypass, please **do not** open a public issue.

Instead, report it privately via GitHub Security Advisories:
https://github.com/Jack026/SwipeSort/security/advisories/new

Please include:
- A clear description of the issue and its potential impact
- Steps to reproduce (and Android version / device if relevant)
- Any suggested fix, if you have one

We aim to acknowledge reports promptly and coordinate a fix before public disclosure.
