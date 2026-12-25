# Contributing to SwipeSort

Thank you for helping improve **SwipeSort**! Contributions that keep the app fast, minimal, privacy-respecting, and rock-solid are always welcome.

## Core Principles

Before opening a pull request, please keep these invariants in mind:

1. **Zero network access** — Never add `INTERNET` or network-related permissions/dependencies.
2. **No permanent deletion** — Always route removals through Android's `MediaStore.createTrashRequest`, never `createDeleteRequest`.
3. **Minimal, readable Rust** — Runtime logic belongs in Rust with no hand-written Java or Kotlin files.
4. **Reproducible packaging** — Keep `Cargo.lock` updated intentionally and ensure `build.py` + `verify.py` continue to pass cleanly.

## Getting Started

1. Follow the prerequisites and build commands in [README.md](README.md#build-from-source).
2. Create a focused branch for your change:
   ```bash
   git checkout -b feat/short-description
   ```
3. Run the local quality checks before pushing:
   ```bash
   cargo fmt --check
   cargo test --locked
   cargo clippy --locked --all-targets -- -D warnings
   ```
4. If you touched `src/`, `tools/`, `res/`, `AndroidManifest.xml`, or build scripts, also build and verify the APK:
   ```bash
   python3 build.py   # or: py -3 build.py on Windows
   python3 verify.py  # or: py -3 verify.py on Windows
   ```

## Codebase Map

| File | Scope |
| --- | --- |
| `src/model.rs` | Pure sorting state, swipe thresholds, undo stack, queue logic, and unit tests |
| `src/media.rs` | Permissions, `MediaStore` queries, thumbnails, and Android consent intents |
| `src/ui.rs` | View updates, touch gestures, and inline video playback |
| `src/lib.rs` | Activity lifecycle, background worker, bounded preview cache, and session persistence |
| `tools/bridge.rs` | Minimal build-time JVM classfile generator (`MainActivity.class`) |
| `res/` & `AndroidManifest.xml` | Layouts, drawables, styles, and permission declarations |

## Submitting Changes

- Keep PRs small and focused on one bug fix, feature, or cleanup.
- Add unit tests in `src/model.rs` whenever changing sorting, undo, filtering, or queue behavior.
- Describe any manual testing performed (device/emulator model and Android version).
