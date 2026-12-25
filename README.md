<p align="center">
  <img src="assets/banner.svg" alt="SwipeSort — Pure-Rust offline Android app for sorting photos and videos" width="100%" />
</p>

<p align="center">
  <a href="https://github.com/Jack026/SwipeSort/actions/workflows/ci.yml"><img src="https://github.com/Jack026/SwipeSort/actions/workflows/ci.yml/badge.svg" alt="Android CI" /></a>
  <a href="https://github.com/Jack026/SwipeSort/actions/workflows/ios.yml"><img src="https://github.com/Jack026/SwipeSort/actions/workflows/ios.yml/badge.svg" alt="iOS CI" /></a>
  <a href="https://github.com/Jack026/SwipeSort/releases"><img src="https://img.shields.io/github/v/release/Jack026/SwipeSort?include_prereleases&amp;label=Release&amp;color=5544C5" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="MIT License" /></a>
  <img src="https://img.shields.io/badge/Android-11%2B_(API_30%E2%80%9336)-3DDC84?logo=android&amp;logoColor=white" alt="Android 11+" />
  <img src="https://img.shields.io/badge/iOS-16%2B_(SwiftUI_%2B_Rust)-000000?logo=apple&amp;logoColor=white" alt="iOS 16+" />
  <img src="https://img.shields.io/badge/Rust-1.88.0-DEA584?logo=rust&amp;logoColor=black" alt="Rust 1.88.0" />
  <img src="https://img.shields.io/badge/Network-No_internet_permission-2E7D32" alt="No internet permission" />
</p>

<p align="center">
  <a href="#why-swipesort">Why SwipeSort</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="#how-it-works">How It Works</a> ·
  <a href="#privacy--safety">Privacy &amp; Safety</a> ·
  <a href="#build-from-source">Android Build</a> ·
  <a href="ios/README.md">iOS App</a> ·
  <a href="#roadmap">Roadmap</a>
</p>

---

## Why SwipeSort?

Cleaning up years of burst shots, screenshots, duplicates, and long videos shouldn't take an afternoon—or risk losing memories you meant to keep. **SwipeSort** turns gallery cleanup into a fast, calm, one-handed ritual:

| | |
| --- | --- |
| **1,718 lines of Rust** | The entire app runtime lives in four readable Rust modules with **one** crate dependency (`jni = "0.21.1"`). |
| **0 Java / Kotlin files** | A 144-line Rust tool (`tools/bridge.rs`) emits the raw JVM `MainActivity.class` bytecode (`0xCAFEBABE`) at build time and feeds it straight into `D8`. |
| **Zero-regret safety net** | Swiping never deletes a file. Everything sits in a reviewable queue until you approve Android's native Trash confirmation dialog. |
| **100% offline & private** | No `INTERNET` permission, no ads, no analytics, no subscriptions, no cloud uploads. Your gallery never leaves your phone. |

<p align="center">
  <img src="assets/workflow.svg" alt="SwipeSort three-step workflow: swipe one card at a time, review queue safely, confirm via Android Trash" width="100%" />
</p>

---

## What Makes It Stand Out

- **Effortless, powerful cleanup** — Filter by All, Photos, or Videos; preview clips right inside the card; undo any decision instantly; and pick up where you left off.
- **Pure-Rust shared core across Android & iOS** — `src/model.rs` drives both the Android app (no Gradle, no Java/Kotlin) and the native iOS 16+ SwiftUI + PhotoKit app ([`ios/`](ios/README.md)) via a zero-dependency C-ABI static library (`ios/rust/`).
- **Machine-verified safety boundary** — On every CI run, [`verify.py`](verify.py) inspects the compiled APK and native `.so` binaries to enforce exact manifest permissions, 16 KB ELF page alignment, exported JNI callbacks, presence of `createTrashRequest`, and **absence** of `createDeleteRequest`.
- **Modern Android privacy** — Scoped `MediaStore` access (API 30–36) with full support for Android 14+ selected-media permissions (`READ_MEDIA_VISUAL_USER_SELECTED`).

---

## Quick Start

Grab a build from [Releases](https://github.com/Jack026/SwipeSort/releases) (or [CI artifacts](https://github.com/Jack026/SwipeSort/actions/workflows/ci.yml)) or [build from source](#build-from-source). Launch SwipeSort and grant media access—on **Android 14+**, you can grant access to selected items only and tap **Access** later to adjust your selection.

| Action | Result |
| --- | --- |
| Swipe right or tap **Keep** | Leave the file untouched and advance to the next card |
| Swipe left or tap **Queue** | Add the file to your review queue (nothing moves yet) |
| Tap **Undo** | Reverse the previous sorting decision |
| Tap **Play** | Preview a video inline without leaving the app |
| Tap **Review queue** | Inspect queued items and total size; tap **Remove** to keep any file |
| Tap **Move to Trash** | Ask Android to move up to 100 items to Trash (cancelling keeps the queue intact) |
| Open **Trash** → **Restore this item** | Ask Android to restore an accessible trashed item |

*Short or mostly vertical drags cancel cleanly so you never trigger accidental swipes. To re-sort kept files after finishing a filter, tap **Revisit kept items**.*

---

## Privacy & Safety

- **Minimal permissions** — Only `READ_EXTERNAL_STORAGE` (max SDK 32), `READ_MEDIA_IMAGES`, `READ_MEDIA_VIDEO`, and `READ_MEDIA_VISUAL_USER_SELECTED`.
- **No network or all-files access** — Zero `INTERNET` permission and zero `MANAGE_EXTERNAL_STORAGE`.
- **No permanent delete** — SwipeSort has no permanent-delete or empty-bin action. Files move only through Android's `MediaStore.createTrashRequest` confirmation sheet.
- **Private local state** — Sorting history stays in app-private storage with `android:allowBackup="false"`. Clearing app data resets history without touching Android Trash.

> See [SECURITY.md](SECURITY.md) for the full permission boundary and private vulnerability reporting instructions.

---

## How It Works

Instead of shipping a heavy Gradle/Kotlin project, SwipeSort compiles Rust directly to `arm64-v8a` and `x86_64` native libraries and generates the minimal Android `Activity` bytecode class from Rust at build time:

```mermaid
flowchart LR
  subgraph Rust["Pure Rust Core (1,718 LOC)"]
    M["src/model.rs<br/>State, swipe &amp; undo"]
    D["src/media.rs<br/>MediaStore &amp; intents"]
    U["src/ui.rs<br/>Views, touch &amp; video"]
    L["src/lib.rs<br/>Lifecycle &amp; cache"]
  end

  B["tools/bridge.rs<br/>144 LOC bytecode emitter"] -->|raw 0xCAFEBABE| C["MainActivity.class"]
  C -->|D8 min-api 30| X["classes.dex"]
  R["res/ &amp; AndroidManifest.xml"] -->|aapt2| P["unsigned.apk"]
  Rust -->|NDK clang · LTO| S["libswipesort.so<br/>arm64-v8a &amp; x86_64"]

  X --> Z["zipalign -P 16 + apksigner"]
  P --> Z
  S --> Z
  Z --> A["build/SwipeSort.apk"]
  A --> V["verify.py<br/>perms · 16KB ELF · no delete API"]
```

### Codebase Overview

| Path | Lines | Responsibility |
| --- | ---: | --- |
| [`src/lib.rs`](src/lib.rs) | 528 | Activity lifecycle, worker queue, bounded preview cache, session persistence |
| [`src/ui.rs`](src/ui.rs) | 515 | View updates, gesture handling, and inline video playback |
| [`src/model.rs`](src/model.rs) | 349 | Swipe thresholds, decisions, filters, undo stack, queue logic, unit tests |
| [`src/media.rs`](src/media.rs) | 326 | Permissions, `MediaStore` cursors, thumbnails, Android consent intents |
| [`tools/bridge.rs`](tools/bridge.rs) | 144 | Zero-dependency JVM classfile generator (`MainActivity.class`) |
| [`res/`](res) & [`AndroidManifest.xml`](AndroidManifest.xml) | — | Layouts, drawables, styles, and minimal permission declarations |
| [`build.py`](build.py) / [`verify.py`](verify.py) | 87 | Cross-platform packager, signer, and automated security/alignment verifier |

---

## Build from Source

### Prerequisites

| Requirement | Version / Details |
| --- | --- |
| **Python** | 3.10 or newer |
| **JDK** | 17 or 21 (`java` and `keytool` on `PATH`) |
| **Rust** | `1.88.0` via `rustup` with `rustfmt`, `clippy`, `aarch64-linux-android`, and `x86_64-linux-android` |
| **Android SDK** | Platform `36`, Build-Tools `36.0.0`, Platform-Tools, and side-by-side NDK `28.2.13676358` |
| **Windows host linker** | Visual Studio Build Tools with *Desktop development with C++* (for native Windows Rust installs) |

> In Android Studio's **SDK Manager**, enable **Show Package Details** to select exact SDK Platform, Build-Tools, and NDK versions.

### Windows (PowerShell)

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

### Output & Signing Notes

- **Output APK:** `build/SwipeSort.apk` (package ID: `app.swipesort.local`)
- **Custom SDK paths:** `build.py` accepts absolute `BUILD_TOOLS`, `ANDROID_JAR`, and `ANDROID_NDK_HOME` overrides.
- **Local test key:** Creates `~/.android/swipesort-test.jks` using the standard local test password—keep it out of version control and use your own private release keystore for distribution.
- **Reinstalls:** Installing an APK signed with a different key requires uninstalling the previous copy first, which clears its private sorting history.

---

## Test Status & Device Checklist

- **Passing**
  - All 10 Rust unit tests pass (`cargo test --locked`).
  - APK signature, 16 KB ELF alignment, JNI exports, and strict permission/no-delete assertions pass via `verify.py`.
  - Android 11 and Android 15 framework simulations with mock media covered swipes, undo, cancellation, trash, restore, and selected-media access.
- **Pending real-device verification**
  - End-to-end playback and file recovery on physical hardware (if you test on a device, please open an issue or PR with your results!).

<details>
<summary><strong>Expand manual device verification checklist</strong></summary>

- [ ] Add two disposable photos and a short video on a fresh emulator or device. Launch SwipeSort, deny media access, verify recovery, then grant access and check each filter.
- [ ] Short-drag a photo and confirm it snaps back. Swipe left to queue it, swipe right to keep the second photo, tap **Undo**, and confirm the second photo returns. Reopen the app and confirm no files moved yet.
- [ ] Play and pause the video; verify leaving playback stops it. Review the queue, remove one item, verify the count, and cancel Android's confirmation sheet to confirm the queue is unchanged.
- [ ] Approve moving only the disposable photo to Trash. Confirm the kept photo remains visible in the gallery. Restore the trashed copy before it expires and compare it with the original. Repeat with a video.
- [ ] On Android 14+, repeat using selected-media access and change the selection while SwipeSort is in the background.

</details>

---

## Roadmap

- [x] Pure-Rust Android runtime with build-time generated `MainActivity.class`
- [x] Native iOS 16+ SwiftUI + PhotoKit app sharing `src/model.rs` via C-ABI ([`ios/`](ios/README.md))
- [x] Automated Android & iOS CI, release workflow, and APK safety verification (`verify.py`)
- [ ] Physical device verification matrix (Android 11–16 & iOS 16+)
- [ ] Optional date / size / folder sorting modes (100% offline)
- [ ] Local session stats (items triaged & total space queued)
- [ ] F-Droid / IzzyOnDroid reproducible build submission

---

## Contributing & License

Contributions are welcome—see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines and local checks.

Licensed under the [MIT License](LICENSE) © 2026 Sourav Jyoti Sahariah.
