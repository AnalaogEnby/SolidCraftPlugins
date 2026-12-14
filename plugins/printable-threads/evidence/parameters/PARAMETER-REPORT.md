# SolidCraft 0.42.0: plugin parameter inputs

Checked the pinned checkout `v0.42.0`, commit `1b1e940cc48e4d1d5d01971a4be20e2e55647066`, and executed the official Linux 0.42.0 CLI. All probes use an isolated XDG profile in this directory. No host source was changed.

## Supported now

Plugin schema fields can be plain strings (`crates/ui-egui/src/plugin_menu.rs:167–168`). A guest can call the read-only `expr.evaluate` command (`crates/engine/src/cmd/parameters.rs:116–122`) with an expression and `kind:"length"`. It returns `ok`, the numeric length in millimetres, the referenced parameter names, or a precise expression error (`parameters.rs:609–639`). Consequently inputs such as `60`, `ThreadDiameter`, `ThreadLength / 2` or `3 cm` are feasible without changing SolidCraft.

The included `inputs.rs` module implements this adapter using the existing plugin's `Runner` and `Error` types. `resolve` returns `Resolved { value_mm, native, references }`; `is_auto` lets the caller select an automatic value; `literal` generates an explicit millimetre expression. Errors retain the plugin input field. The module passed four focused unit tests plus Clippy `-D warnings`.

Numeric JSON values and numeric text literals become explicit native `<value> mm` expressions. This keeps the plugin's numeric millimetre convention even when the document uses inches. Other expressions are evaluated without forcing `unit:mm`, and their original source is preserved for native expression fields, so the evaluator and the final native feature use the same document defaults. An inch-document probe confirms `ThreadLength + 0.1` evaluates and is used natively as 10.54 mm when ThreadLength is 8 mm. Users should write units explicitly when mixing unitless numbers into expressions across document-unit systems.

## Persistent links versus values resolved at execution

Native Thread feature storage has:

- `designation: Option<String>` (`crates/doc/src/document.rs:1084`).
- `length: Option<Expr>` with expression walk metadata (`document.rs:1087–1088`).
- Chamfer angle/depth as `Expr` (`document.rs:1118–1122`).
- Explicit runout length as an expression.

The native constructor validates designation immediately as a literal thread name (`crates/engine/src/cmd/features.rs:4046`, `4060–4061`). During rebuild it forwards designation without parameter evaluation (`crates/doc/src/eval_thread.rs:811`) and parses it literally (`eval_thread.rs:243`). Length is evaluated against current parameter values (`eval_thread.rs:802`); chamfer expressions likewise (`eval_thread.rs:831–832`). `timeline.redefine` reuses this constructor (`crates/engine/src/cmd/edit.rs:2222`), so it does not expose another route for a dynamic designation.

Thus length and independently authored chamfer/runout values can be actual persistent parameter links. Diameter, pitch and radial clearance can be accepted as parameter inputs but must be numerically resolved into an `M<number>x<number>` designation when the plugin runs. Those values are a snapshot, rather than automatically linked after the guest returns. External shaft-clearance offsets should also use the resolved snapshot rather than a changing clearance expression, otherwise the shaft could later change while its thread designation remains fixed.

Omitting designation can make the native command choose from cylinder geometry and a native standard-size table (`eval_thread.rs:244–252`), but that path does not provide arbitrary pitch/clearance expressions. WIT has an explicit entry only, without a parameter-change callback; `docs/plugin-runtime.md:143–147` explicitly excludes automatically replaying plugin code on parameter changes. Full dynamic D/P/c would require a host extension or a separately proved parametric geometry workflow.

## Actual host probes

- `ThreadDiameter + 2 * ThreadClearance`, with 60 mm and 0.35 mm parameters, returns **60.7 mm**, and both references.
- `ThreadPitch` returns 3 mm; `ThreadLength` returns 8 mm; `3 cm` returns 30 mm.
- Unknown parameters and adding a length to an angle return `ok:false` with clear errors.
- A modelled native internal M60.7x3 thread with `length:"ThreadLength"` stores that expression unchanged. Changing ThreadLength **8 → 12 mm** reports **recomputed:1**, with no errors; body volume changes **72307.58765075034 → 72723.6798372326 mm³**. `parameters.users` identifies the Thread feature as driven by the parameter.
- Changing the input parameters used to prepare the designation afterwards (Diameter 60→62, Pitch 3→4, Clearance 0.35→0.5) each reports **recomputed:0**. The native designation stays **M60.7x3** and the body volume remains **72723.6798372326 mm³**.
- Both `M(ThreadDiameter + 2 * ThreadClearance)xThreadPitch` and the name of a text parameter containing `M60.7x3` are refused as `unknown metric thread`.
- In an inch document, `expr.evaluate` and a native cosmetic thread agree on the 10.54 mm result of `ThreadLength + 0.1`; a numeric plugin literal `20` is emitted as `20 mm`, preserving the millimetre convention.

Scripts and raw results are adjacent: `probe_params.py`, `expressions-results.json`, `native_length_link-results.json`, both designation-refusal stderr files, and `inch_units-results.json`. `native_length_link.sc` preserves the final model for reopening.
