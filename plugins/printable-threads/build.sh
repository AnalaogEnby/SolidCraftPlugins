#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --locked --release --lib --target wasm32-unknown-unknown
mkdir -p dist
"${WASM_TOOLS:-wasm-tools}" component new "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/solidcraft_printable_threads.wasm" -o dist/plugin.wasm
"${WASM_TOOLS:-wasm-tools}" validate dist/plugin.wasm
python3 scripts/licenses.py
python3 scripts/package.py --wasm dist/plugin.wasm
