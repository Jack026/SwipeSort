# SwipeSort for Android

SwipeSort lets you sort local photos and videos with one hand. It runs on Android 11 or newer, with 64-bit ARM and x86-64 builds in one APK. This is a locally signed test build.

## Use it

1. Install the APK and open SwipeSort. Grant photo and video access. On Android 14 or newer, you can limit access to selected media and use **Select** later to change it.
2. Swipe **right** to keep. Swipe **left** to queue for Trash. A short or mostly vertical drag cancels. The buttons do the same thing. **Undo** reopens your latest choice. To see kept items again, finish the current filter and tap **Revisit kept items**.
3. Use **Play** for a video and tap the video for Android's playback controls. Tap **Done** to return.
4. Tap **Review queue**. Use **Prev** and **Next** to inspect the selection. **Remove** takes one file out of the queue. Tap **Move to Trash** and check Android's confirmation. Cancel to keep the queue. Each batch has at most 100 items.
5. Use **Trash** to browse accessible items in Android's media trash. Tap **Restore this item** to request restoration. Other apps or cloud services can have separate bins. Android may permanently remove expired media. Trashing a file may leave its storage occupied until expiry.

Use disposable copies for your first test, then confirm that you can restore them on your device. Keep independent backups of important media. This app has no permanent deletion or empty-bin action.

## Project

All authored runtime logic is Rust. Android XML defines layout and styles. The Rust bridge generator in tools emits a small JVM class at build time. It loads the native library, calls the parent Activity lifecycle and forwards events to Rust. Android's D8 converts it into DEX. There are no hand-written Java or Kotlin files in this project. Python only runs build and verification tools.

| Location | Purpose |
| --- | --- |
| src/model.rs | Swipe thresholds, decisions, filters, undo, queue, identity checks and unit tests |
| src/media.rs | Permissions, MediaStore cursors, thumbnails and Android consent requests |
| src/ui.rs | View updates, gestures and video playback |
| src/lib.rs | Lifecycle, worker queue, bounded preview cache and session handling |
| tools/bridge.rs | Generates the Android framework callback class |
| res and AndroidManifest.xml | Android resources and permission declarations |

Media stays on the device. The manifest has no network, all-files or media-management permission. Identifiers and metadata used to recognize past decisions are saved in private, non-backed-up app storage. Clearing the app's storage resets sorting history. It does not empty Android Trash. Android controls media access, thumbnails, supported video codecs and how long trashed items stay recoverable. A limited permission grant can hide some items from the app.

## Build on Windows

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

## Linux and macOS

Install the same SDK components, Rust toolchain and targets. Set ANDROID_HOME to your SDK root. Follow the Rust commands above, using python3 in place of py -3. The packager also accepts absolute BUILD_TOOLS, ANDROID_JAR and ANDROID_NDK_HOME paths for custom installations.

The packager creates a local test key in the .android folder of your home directory. It uses the conventional test password and is for local testing only. Keep it out of version control. Use your own private release-signing process for distribution.

## Verify with disposable files

- On a fresh emulator, add two sample photos and a short video. Launch the app. Deny access and check the recovery path. Grant access, then check each filter.
- Short-drag a photo. Its position should reset. Queue it by swiping left, swipe right on the second, then undo. Confirm that the second photo returns. Reopen the app. No image should have moved yet.
- Play and pause the video. Check that leaving playback stops it. Review the queue and remove one item. Check the count. Cancel Android's confirmation and verify the queue is unchanged.
- Approve moving just the disposable photo. Verify the kept photo remains visible in the device gallery. Restore the trashed copy before it expires. Compare the restored file with the original. Repeat on a video.
- On Android 14 or newer, repeat with selected-media access and change that selection while the app is in the background.

## Android references

- https://developer.android.com/training/data-storage/shared/media
- https://developer.android.com/reference/android/provider/MediaStore
- https://developer.android.com/about/versions/14/changes/partial-photo-video-access
