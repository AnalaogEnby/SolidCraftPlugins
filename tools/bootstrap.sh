#!/usr/bin/env bash
# Explicit opt-in developer setup. Downloads only official Rust/tool registry packages.
set -euo pipefail
command -v cargo >/dev/null || { echo 'Install Rust with rustup from https://rustup.rs, then rerun this script.' >&2; exit 1; }
rustup target add wasm32-unknown-unknown
rustup component add rustfmt clippy
if ! command -v wasm-tools >/dev/null; then
  cargo install --locked wasm-tools --version 1.263.0
fi
cargo --version
wasm-tools --version
python3 --version
