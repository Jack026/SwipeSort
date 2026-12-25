# SwipeSort

**Swipe right to keep. Swipe left to queue. Review before anything moves.**

SwipeSort is a fast, offline Android app for triaging photos and videos one card at a time. Filter your gallery by media type, preview videos inline, and pick up right where you left off. Swiping only records your decision locally—nothing moves until you review your queue and confirm with Android.

![Platform](https://img.shields.io/badge/Android-11%2B_(API_30%E2%80%9336)-3DDC84?logo=android&logoColor=white)
![Language](https://img.shields.io/badge/Rust-1.88.0-DEA584?logo=rust&logoColor=black)
![ABI](https://img.shields.io/badge/ABI-ARM64_%7C_x86__64-555555)
![Privacy](https://img.shields.io/badge/Network-No_internet_permission-2E7D32)

> [!IMPORTANT]
> **Test build notice:** Try SwipeSort with disposable copies first. Android can permanently remove expired items from Trash, and cloud gallery apps may maintain their own separate bins.

---

## Features

- **Card-by-card triage** — Swipe through local photos and videos without risking accidental deletion.
- **Safety-first queue** — Queued items stay untouched until you review them and approve Android's Trash confirmation dialog (up to 100 items per batch).
- **Undo & revisit** — Undo your last decision at any time, or revisit kept items after finishing a filter.
- **Built-in video preview** — Play clips directly inside the app before deciding.
- **Media filtering & resume** — Filter by media type and pick up where you left off; sorting history persists locally.
- **Fully offline, zero Java/Kotlin** — Built in Rust with no network permission, no analytics, and no cloud access.

---

## Quick Start

Install the APK on a supported device or [build it from source](#build-from-source). Launch SwipeSort and grant media access. On **Android 14+**, you can choose selected items and tap **Select** later to update access.

| Action | Behavior |
| --- | --- |
| Swipe right or tap **Keep** | Leaves the file unchanged and advances to the next card |
| Swipe left or tap **Queue** | Adds the file to the review queue |
| Tap **Undo** | Reverses the last sorting decision |
| Tap **Play** | Previews the current video in the app |
| Tap **Review queue** | Shows queued items and total size; tap **Remove** to take a file out |
| Tap **Move to Trash** | Prompts Android to move up to 100 items (cancelling keeps the queue intact) |
| Open **Trash** → **Restore this item** | Prompts Android to restore an accessible trashed file |

*Short or mostly vertical drags cancel the swipe automatically. To re-sort kept files, finish the current filter and tap **Revisit kept items**.*

---

## Privacy & Storage

- **Scoped media access** — Uses Android's [MediaStore](https://developer.android.com/reference/android/provider/MediaStore) with read permissions for images and videos, and supports [selected media access](https://developer.android.com/about/versions/14/changes/partial-photo-video-access) on Android 14+.
- **Minimal permissions** — No `INTERNET` permission and no all-files access (`MANAGE_EXTERNAL_STORAGE`).
- **Private local history** — Sorting state is stored in private app storage with backups disabled (`allowBackup="false"`). Clearing app data resets history without affecting Android Trash.
- **No permanent deletion** — SwipeSort has no permanent-delete or empty-bin action. Trashed files may continue to occupy storage until Android clears them.

---

## Build from Source

### Prerequisites

| Requirement | Version / Details |
| --- | --- |
| **Python** | 3.10 or newer |
| **JDK** | 17 or 21 (`java` and `keytool` on `PATH`) |
| **Rust** | `1.88.0` via `rustup` with `rustfmt`, `clippy`, `aarch64-linux-android`, and `x86_64-linux-android` targets |
| **Android SDK** | Platform `36`, Build-Tools `36.0.0`, Platform-Tools, and side-by-side NDK `28.2.13676358` |
| **Windows host linker** | Visual Studio Build Tools with *Desktop development with C++* (for native Windows Rust installs) |

> [!TIP]
> In Android Studio's **SDK Manager**, enable **Show Package Details** to install the exact SDK Platform, Build-Tools, and NDK versions listed above.

### Windows (PowerShell)

Run the following from the repository root (adjust `$env:ANDROID_HOME` if your SDK is installed elsewhere):

```powershell
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"

rustup toolchain install 1.88.0 --profile minimal --component rustfmt,clippy
rustup override set 1.88.0
rustup target add aarch64-linux-android x86_64-linux-android

cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings

py -3 build.py
py -3 verify.py
```

### Linux & macOS

Install the same SDK components, Rust toolchain, and targets, export `ANDROID_HOME` to your SDK root, and run the same commands using `python3` instead of `py -3`:

```bash
export ANDROID_HOME="$HOME/Android/Sdk" # adjust if needed

rustup toolchain install 1.88.0 --profile minimal --component rustfmt,clippy
rustup override set 1.88.0
rustup target add aarch64-linux-android x86_64-linux-android

cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings

python3 build.py
python3 verify.py
```

### Build Output & Signing

- **Output APK:** `build/SwipeSort.apk`
- **Package ID:** `app.swipesort.local`
- **Custom paths:** `build.py` also honors absolute `BUILD_TOOLS`, `ANDROID_JAR`, and `ANDROID_NDK_HOME` environment variables.
- **Test keystore:** The packager creates a local test signing key in `~/.android` using the standard test password. It is for local testing only—do not commit it, and use your own release-signing pipeline for distribution.
- **Updating installs:** If an older APK was signed with a different key, Android will reject an in-place update. Uninstalling the previous copy clears its private sorting history, so review any pending choices first.

---

## Architecture

All runtime logic is authored in **Rust**. Android XML defines layouts and styles, and there are **no hand-written Java or Kotlin files** in the project. At build time, `tools/bridge.rs` emits a minimal JVM `Activity` bridge that loads the native library and forwards lifecycle and UI events to Rust; Android's `D8` compiles it into DEX. Python is used solely for build and verification scripts (`build.py` and `verify.py`).

| Path | Responsibility |
| --- | --- |
| [`src/model.rs`](src/model.rs) | Swipe thresholds, decisions, filters, undo stack, queue logic, identity checks, and unit tests |
| [`src/media.rs`](src/media.rs) | Permissions, `MediaStore` cursors, thumbnails, and Android consent requests |
| [`src/ui.rs`](src/ui.rs) | View updates, gesture handling, and in-app video playback |
| [`src/lib.rs`](src/lib.rs) | App lifecycle, worker queue, bounded preview cache, and session handling |
| [`tools/bridge.rs`](tools/bridge.rs) | Generates the Android framework callback class at build time |
| [`res/`](res) & [`AndroidManifest.xml`](AndroidManifest.xml) | Layouts, drawables, styles, and permission declarations |
| [`build.py`](build.py) / [`verify.py`](verify.py) | Packaging, signing, and APK verification scripts |

---

## Test Status

- **Verified**
  - Signed APK passes signature and alignment checks.
  - All 10 Rust unit tests pass.
  - Android 11 and Android 15 framework simulations (with mock media) verified swipes, undo, cancellation, trash, and restore.
  - Android 15 simulation additionally verified selected-media access.
- **Pending real-device verification**
  - Real-device video playback and end-to-end file recovery remain unverified (the full Android emulator did not finish booting during testing).

### Device Verification Checklist

- [ ] On a fresh emulator or device, add two disposable photos and a short video. Launch SwipeSort, deny media access, verify the recovery path, then grant access and test each filter.
- [ ] Short-drag a photo and confirm its position snaps back. Swipe left to queue it, swipe right to keep the second photo, then tap **Undo** and verify the second photo returns. Reopen the app and confirm no files have moved yet.
- [ ] Play and pause the video; confirm leaving playback stops it. Open **Review queue**, remove one item, verify the count updates, and cancel Android's confirmation dialog to confirm the queue is unchanged.
- [ ] Approve moving only the disposable photo to Trash. Verify the kept photo stays visible in the gallery. Restore the trashed copy before it expires and compare it with the original. Repeat with a video.
- [ ] On Android 14+, repeat using selected-media access and modify the selection while SwipeSort is in the background.
