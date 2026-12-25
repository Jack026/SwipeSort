# SwipeSort

**Swipe right to keep. Swipe left to queue. Review before anything moves.**

SwipeSort is an offline Android app for sorting photos and videos one card at a time. Filter your gallery by media type, preview a clip, and pick up where you left off. A swipe only records your choice. Android asks for confirmation before moving files to Trash.

**Android 11+** · **Rust** · **ARM64 and x86-64** · **No internet permission**

> [!IMPORTANT]
> This is a test build. Try it with disposable copies first. Android can permanently remove expired items from Trash, and cloud galleries may have separate bins.

## Quick start

Install the APK on a supported device or [build it from source](#build-from-source). Open SwipeSort and grant media access. On Android 14 and newer, you can share selected items and tap **Select** later to change them.

| Action | Result |
| --- | --- |
| Swipe right or tap **Keep** | Leave the file unchanged and advance to the next card |
| Swipe left or tap **Queue** | Add the file to the review queue |
| Tap **Undo** | Reverse the last sorting decision |
| Tap **Play** | Preview a video in the app |
| Tap **Review queue** | Inspect the selection and total size. Use **Remove** to take a file out of the queue |
| Tap **Move to Trash** | Ask Android to move up to 100 items. Cancelling preserves the queue |
| Open **Trash** and tap **Restore this item** | Ask Android to restore an accessible file |

Short or mostly vertical drags cancel the swipe. To sort kept files again, finish the current filter and tap **Revisit kept items**.

## Privacy and storage

SwipeSort uses Android’s [MediaStore](https://developer.android.com/reference/android/provider/MediaStore) to access local media. It requests read permissions for photos and videos and supports [selected media access](https://developer.android.com/about/versions/14/changes/partial-photo-video-access). It requests no network or all-files access.

Sorting history stays in private app storage excluded from backups. Clearing app data resets the history and leaves Android Trash alone. SwipeSort has no permanent-delete or empty-bin command. Trashed files can still occupy storage until Android removes them.

## Build from source

### Windows

Install Python 3.10 or newer, a JDK 17 or 21 with java and keytool on PATH, and Rust through rustup. A native Windows Rust installation needs its usual host linker, typically Visual Studio Build Tools with the Desktop development with C++ workload. In Android Studio's SDK Manager install Android SDK Platform 36, Build-Tools 36.0.0, Android SDK Platform-Tools and side-by-side NDK 28.2.13676358. Enable Show Package Details to select exact versions.

Open PowerShell in this extracted folder. Adjust the SDK location if yours differs.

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

The output is **build/SwipeSort.apk**. The package name is **app.swipesort.local**. If another copy was signed with a different key, Android will reject an in-place update. Uninstalling the previous copy clears its private history. Review any pending choices first.

### Linux and macOS

Install the same SDK components, Rust toolchain and targets. Set ANDROID_HOME to your SDK root. Follow the Rust commands above, using python3 in place of py -3. The packager also accepts absolute BUILD_TOOLS, ANDROID_JAR and ANDROID_NDK_HOME paths for custom installations.

The packager creates a local test key in the .android folder of your home directory. It uses the conventional test password and is for local testing only. Keep it out of version control. Use your own private release-signing process for distribution.

## How it works

All authored runtime logic is Rust. Android XML defines layout and styles. The Rust bridge generator in tools emits a small JVM class at build time. It loads the native library, calls the parent Activity lifecycle and forwards events to Rust. Android's D8 converts it into DEX. There are no hand-written Java or Kotlin files in this project. Python only runs build and verification tools.

| Location | Purpose |
| --- | --- |
| src/model.rs | Swipe thresholds, decisions, filters, undo, queue, identity checks and unit tests |
| src/media.rs | Permissions, MediaStore cursors, thumbnails and Android consent requests |
| src/ui.rs | View updates, gestures and video playback |
| src/lib.rs | Lifecycle, worker queue, bounded preview cache and session handling |
| tools/bridge.rs | Generates the Android framework callback class |
| res and AndroidManifest.xml | Android resources and permission declarations |

## Test status

The signed APK passed signature and alignment checks. All 10 Rust unit tests passed. Android 11 and 15 framework simulations with mock media covered swipes, undo, cancellation, trash and restore. The Android 15 simulation also covered selected-media access.

Real-device playback and file recovery remain unverified. The full Android emulator did not finish booting during testing.

### Device checklist

- On a fresh emulator, add two sample photos and a short video. Launch the app. Deny access and check the recovery path. Grant access, then check each filter.
- Short-drag a photo. Its position should reset. Queue it by swiping left, swipe right on the second, then undo. Confirm that the second photo returns. Reopen the app. No image should have moved yet.
- Play and pause the video. Check that leaving playback stops it. Review the queue and remove one item. Check the count. Cancel Android's confirmation and verify the queue is unchanged.
- Approve moving just the disposable photo. Verify the kept photo remains visible in the device gallery. Restore the trashed copy before it expires. Compare the restored file with the original. Repeat on a video.
- On Android 14 or newer, repeat with selected-media access and change that selection while the app is in the background.
