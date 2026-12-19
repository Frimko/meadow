#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
if [ "$(uname -s)" != Darwin ]; then
    echo "Run this script on macOS." >&2
    exit 1
fi
# Prefer the native rustup toolchain on Macs that also have Intel Homebrew.
if [ -x "$HOME/.cargo/bin/rustup" ]; then
    export PATH="$HOME/.cargo/bin:$PATH"
fi
export CARGO_TARGET_DIR="$PWD/target"
cargo build --release --locked --bin meadow
app="dist/Meadow.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
install -m 755 target/release/meadow "$app/Contents/MacOS/meadow"
install -m 644 assets/Info.plist "$app/Contents/Info.plist"
install -m 644 assets/Meadow.icns "$app/Contents/Resources/Meadow.icns"
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - --timestamp=none "$app"
codesign --verify --strict "$app"
echo "$PWD/$app"
