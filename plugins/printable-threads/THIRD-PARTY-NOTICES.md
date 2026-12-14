# Third-party notices

`wit/plugin.wit` is copied without modification from
[SolidCraft v0.42.0](https://github.com/tangency-labs/solidcraft/blob/v0.42.0/crates/craft-plugin/wit/plugin.wit),
commit `1b1e940cc48e4d1d5d01971a4be20e2e55647066`.
Copyright (c) 2026 SolidCraft contributors. Licensed under MIT or Apache-2.0;
both upstream licence texts are included as `LICENSE-SOLIDCRAFT-MIT` and
`LICENSE-SOLIDCRAFT-APACHE`.

The original guest source is MIT licensed. Cargo.lock records its dependencies.
The WebAssembly component contains MIT/Apache-2.0 Rust dependencies and generated
bindings; it contains no SolidCraft modelling kernel. The host retains responsibility
for native CAD construction.

Runtime dependencies: serde_json 1.0.154, serde_core 1.0.229, itoa 1.0.19,
memchr 2.8.3, zmij 1.0.23, wit-bindgen 0.46.0, and bitflags 2.13.2.
Their MIT/Apache-2.0 licences and copyright notices are included in
`THIRD-PARTY-LICENSES.txt` (generated from the Cargo registry source used to build).
