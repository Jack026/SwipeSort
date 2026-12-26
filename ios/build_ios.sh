#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

MODE="${1:-simulator}" # "simulator" or "device" or "all"
RUST_MANIFEST="rust/Cargo.toml"
OUT="build"
XCFRAMEWORK="$OUT/SwipeSortCore.xcframework"
HEADERS="SwipeSort/Bridge"

mkdir -p "$OUT"
rm -rf "$XCFRAMEWORK"

build_target() {
  local target="$1"
  echo "==> Building Rust core for $target"
  rustup target add "$target" >/dev/null
  cargo build --manifest-path "$RUST_MANIFEST" --release --target "$target"
}

if [[ "$MODE" == "simulator" ]]; then
  ARCH="$(uname -m)"
  if [[ "$ARCH" == "arm64" ]]; then
    SIM_TARGET="aarch64-apple-ios-sim"
  else
    SIM_TARGET="x86_64-apple-ios"
  fi
  build_target "$SIM_TARGET"
  xcodebuild -create-xcframework \
    -library "rust/target/$SIM_TARGET/release/libswipesort_ios.a" \
    -headers "$HEADERS" \
    -output "$XCFRAMEWORK"
elif [[ "$MODE" == "device" ]]; then
  build_target "aarch64-apple-ios"
  xcodebuild -create-xcframework \
    -library "rust/target/aarch64-apple-ios/release/libswipesort_ios.a" \
    -headers "$HEADERS" \
    -output "$XCFRAMEWORK"
elif [[ "$MODE" == "all" ]]; then
  build_target "aarch64-apple-ios"
  build_target "aarch64-apple-ios-sim"
  build_target "x86_64-apple-ios"
  mkdir -p "$OUT/sim-universal"
  lipo -create \
    "rust/target/aarch64-apple-ios-sim/release/libswipesort_ios.a" \
    "rust/target/x86_64-apple-ios/release/libswipesort_ios.a" \
    -output "$OUT/sim-universal/libswipesort_ios.a"
  xcodebuild -create-xcframework \
    -library "rust/target/aarch64-apple-ios/release/libswipesort_ios.a" \
    -headers "$HEADERS" \
    -library "$OUT/sim-universal/libswipesort_ios.a" \
    -headers "$HEADERS" \
    -output "$XCFRAMEWORK"
else
  echo "Usage: $0 [simulator|device|all]" >&2
  exit 1
fi

echo "==> Generating Xcode project via XcodeGen"
xcodegen generate --spec project.yml

if [[ "$MODE" == "simulator" || "$MODE" == "all" ]]; then
  echo "==> Building SwipeSort (iOS Simulator, unsigned)"
  XCODE_ARGS=(
    -project SwipeSort.xcodeproj
    -scheme SwipeSort
    -configuration Debug
    -sdk iphonesimulator
    -destination "generic/platform=iOS Simulator"
    -derivedDataPath "$OUT/DerivedData"
    CODE_SIGNING_ALLOWED=NO
  )
  if [[ "$MODE" == "simulator" ]]; then
    XCODE_ARGS+=("ARCHS=$ARCH" "ONLY_ACTIVE_ARCH=YES")
  fi
  xcodebuild "${XCODE_ARGS[@]}" build
fi

echo "==> Done! Open ios/SwipeSort.xcodeproj in Xcode to run on a Simulator or sign for a device."
