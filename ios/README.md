# SwipeSort for iOS

The iOS app brings **SwipeSort** to **iOS 16+** using native **SwiftUI + PhotoKit + AVKit** powered by the **exact same Rust sorting core** (`../src/model.rs`) as Android.

## Shared-Core Architecture

```text
ios/
├── rust/                    # Zero-dependency C-ABI wrapper around ../src/model.rs
│   ├── Cargo.toml           # Produces staticlib: libswipesort_ios.a
│   └── src/lib.rs           # C exports (ss_deck_*, ss_swipe_choice, ss_format_size)
├── SwipeSort/
│   ├── Bridge/swipesort_core.h
│   ├── Core/SwipeSortCore.swift
│   ├── Services/MediaStore.swift      # Offline PhotoKit (isNetworkAccessAllowed = false)
│   ├── ViewModel/SwipeSortViewModel.swift
│   ├── Views/ContentView.swift        # Swipe deck, review queue, Recently Deleted info
│   ├── Views/VideoPlayerSheet.swift   # AVKit inline playback
│   ├── App/SwipeSortApp.swift & SwipeSortTheme.swift
│   └── Resources/Info.plist & Assets.xcassets
├── project.yml              # XcodeGen project spec
└── build_ios.sh             # Builds XCFramework + Xcode project + Simulator build
```

## Privacy & Platform Differences vs. Android

- **Strictly offline:** `PHImageRequestOptions.isNetworkAccessAllowed = false` and `PHVideoRequestOptions.isNetworkAccessAllowed = false` — SwipeSort never downloads from iCloud or contacts any server.
- **Selected-media support:** Handles both Full Access and iOS **Limited Photo Library** mode (`PHPhotoLibraryPreventAutomaticLimitedAccessAlert = true` with an in-app **Select** button).
- **Backup-excluded history:** Sorting progress persists to `Application Support/session-v1` with `isExcludedFromBackup = true`.
- **Recently Deleted behavior:** Calling `PHAssetChangeRequest.deleteAssets(_:)` always triggers Apple's native confirmation sheet and moves items to **Photos → Recently Deleted** (recoverable for ~30 days). Because iOS does not expose a third-party restore API for Recently Deleted, the Trash tab guides you straight to Apple Photos.

## Build on macOS (Xcode 15+)

```bash
brew install xcodegen
rustup toolchain install 1.88.0 --profile minimal
rustup override set 1.88.0

cd ios
./build_ios.sh simulator   # or: device / all
```

Then open `ios/SwipeSort.xcodeproj` in Xcode, select your Apple Developer signing team under **Signing & Capabilities**, and run on your iPhone or Simulator.

> **Windows / Linux note:** Compiling SwiftUI and PhotoKit binaries requires macOS with Xcode. The GitHub Actions workflow in `.github/workflows/ios.yml` builds and verifies the iOS Simulator app automatically on `macos-latest`.
