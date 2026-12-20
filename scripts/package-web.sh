#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
if [ -x "$HOME/.cargo/bin/rustup" ]; then
    export PATH="$HOME/.cargo/bin:$PATH"
fi

target=wasm32-unknown-unknown
export CARGO_TARGET_DIR="$PWD/target"
if ! rustup target list --installed | grep -qx "$target"; then
    rustup target add "$target"
fi

# wasm-bindgen needs exactly the same schema version as the Rust dependency.
version=$(awk -F '"' '/^name = "wasm-bindgen"$/ { getline; print $2; exit }' Cargo.lock)
export PATH="$CARGO_TARGET_DIR/tools/bin:$PATH"
if [ "$(wasm-bindgen --version 2>/dev/null || true)" != "wasm-bindgen $version" ]; then
    cargo install wasm-bindgen-cli --version "=$version" --locked \
        --root "$CARGO_TARGET_DIR/tools" --bin wasm-bindgen
fi

cargo build --target "$target" --release --locked --bin meadow
out=dist/web
mkdir -p "$out"
wasm-bindgen --target web --no-typescript --out-dir "$out" \
    "$CARGO_TARGET_DIR/$target/release/meadow.wasm"
cp web/index.html "$out/"
echo "$PWD/$out"
