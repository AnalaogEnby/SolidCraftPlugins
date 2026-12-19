# Third-party notices

`wit/plugin.wit` is copied without modification from
[SolidCraft v0.67.1](https://github.com/tangency-labs/solidcraft/blob/v0.67.1/crates/craft-plugin/wit-0.1/plugin.wit)
(`crates/craft-plugin/wit-0.1/plugin.wit`, the frozen `craft:plugin@0.1.0` contract).
Copyright (c) 2026 SolidCraft contributors. Licensed under MIT or Apache-2.0;
both upstream licence texts are included as `LICENSE-SOLIDCRAFT-MIT` and
`LICENSE-SOLIDCRAFT-APACHE`.

The plugin source is MIT licensed. Cargo.lock records its dependencies (serde_json and
wit-bindgen with their MIT/Apache-2.0 dependencies); their licence texts are collected into
`THIRD-PARTY-LICENSES.txt` at build time. The component contains no SolidCraft kernel code:
sections, fitting and sketches are done by the host's native commands.
