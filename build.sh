#!/bin/sh
# Builds the game into one self-contained page: dist/index.html
set -e
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
WB="${WASM_BINDGEN:-wasm-bindgen}"
"$WB" --target no-modules --no-typescript --out-dir target/web target/wasm32-unknown-unknown/release/tidelantern.wasm
python3 web/pack.py
