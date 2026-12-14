# Repository import verification

- Source restored from the published Printable Threads0.3.0 archive, not reconstructed
  from chat descriptions. Original archive SHA-256 confirmed against the earlier release.
- Original source modules, manifest, WIT, contract tests, examples and historical evidence retained.
- Original release ZIP remains byte-for-byte unchanged in releases/0.3.0.
- New developer environment: Rust1.100.1, wasm-tools1.263.0.
- Current checks passed: cargo fmt --check; all40 Rust tests; Clippy all-targets with
  warnings denied; core WASM compilation; component wrapping/validation; licence
  collection; ZIP integrity and exactly one plugin.json; shell/Python syntax.
- The portable package builder was exercised using both the historical component and
  a newly compiled component. Source included in the new ZIP was extracted and built
  again to check the source handover path.
- Build/test scripts use repository-relative paths and isolated ignored host output.
  Historical evidence remains archived with its original paths and reports.
- No SolidCraft CAD host or GUI tests were rerun in this import environment. The
  shipped historical native/desktop reports describe the earlier0.3.0 verification.
- GitHub CI is configured to repeat Rust/build/package checks after upload; its result
  must be read from GitHub Actions, not inferred from this local report.
