# Printable Threads 0.3.0

Independent native-command plugin for SolidCraft **0.42.0 desktop**. This release
uses one menu/ribbon action, detects each selected cylindrical face as internal
or external, and produces native modeled right-hand metric threads.

## Install

Download the versioned ZIP from the private download page. Choose **Plugins >
Install plugin...**, replace the installed package, then restart SolidCraft once
to refresh any open/cached plugin forms. Existing native features keep their values.

## One dialog

Select 1–32 cylindrical faces on source parts and open **Printable thread**.
The plugin detects the side through the native evaluator, not a diameter or
surface-normal guess. Mixed internal/external selections are supported in one
atomic transaction and one Undo step.

| Input | Meaning |
|---|---|
| Sizing mode: Manual | Use the fields below. Each scalar field can also contain `auto`. |
| Sizing mode: Auto | Calculate nominal diameter, ISO coarse pitch and clearance **at Run**. Thread length remains as entered. |
| Start end | `Top`, `Bottom`, or `Picked end`; default `Top`. |
| Nominal diameter / Pitch | Number in mm, SolidCraft length expression, or `auto`. Defaults `60` / `3`. |
| Thread length | Number, persistent length expression, or `auto` for the complete selected cylinder; default `20`. |
| Internal radial clearance | Used on internal faces only; default `0.35`. `auto` applies the calibrated preset with a small-pitch cap. |
| External radial clearance | Used on external faces only; default `0`. Positive values offset the complete selected shaft inward. |
| 45-degree lead-in | Optional, default off; applied at the chosen start end. |
| Lead-in depth | Number, linked expression, or `auto` = 0.613435 × pitch. |
| External start override | `Same as Start`, `Top`, `Bottom`, or `Picked end`. |

Top means the endpoint with larger world Z. For an axis perpendicular to Z,
the larger Y endpoint is used, then X if also perpendicular to Y. Bottom is the
opposite endpoint. This convention is independent of the native cylinder axis's
sign. Picked end retains the old nearest-pick behavior; a middle pick with a
lead-in is refused.

Example: for two vertical cylinders 20 mm and 5 mm long, both starting at world
Z=0, `Start=Top`, `Thread length=5` generates spans Z=15..20 and Z=0..5. Pick
locations near the lower ends cannot reverse this explicit choice. If both hole
mouths instead lie at Z=20, both Top-limited threads lie at Z=15..20.

For the user's part with a female opening above and a male end below, use
`Start=Top` and `External start override=Bottom`. With nominal 60, pitch 3,
internal clearance 0.35 and external clearance 0, the pair is **M60.7x3 inside**
and **M60x3 outside**, preserving the successful print calibration.

## Mixed matching and automatic sizing

All mixed targets share the nominal diameter and pitch. With `diameter=auto`,
a mixed selection takes its common nominal diameter from the selected external
cylinder(s), so an existing tap-drill-sized internal bore does not become the
wrong nominal size. External reference diameters must agree; otherwise select a
matching group or enter a suitable common nominal diameter.

On internal-only selections `diameter=auto` assumes that the smooth cylinder is
a **nominal blank**, not a tap drill. A smooth surface cannot reveal intended
thread pitch or tap-drill nominal size. Automatic pitch is an ISO coarse-table
suggestion. **M60 coarse is 5.5 mm; keep pitch 3 manually for M60x3.**

Internal `clearance=auto` is `min(0.35 mm, 5*sqrt(3)*P/32)`: the transferred
PLA/horizontal starting preset, limited to half the native radial profile depth.
Only M60x3 with 0.35 mm radial has physical print feedback. Other sizes still
need calibration. Manual or combined mating clearances that remove all radial
engagement are refused. Unsuitable internal bore diameters are prepared to the
effective minor cylinder before threading, affecting the entire selected face.

## Auto button limitation in SolidCraft 0.42.0

This host exposes static schema forms, no guest UI controls or field-change
callbacks. The guest runs only at Run. Therefore **Auto mode computes at Run;
it does not prefill the open dialog**, and this release contains no fake Auto
button. A real calculate-and-prefill button requires a SolidCraft host/API change.
The earlier separate read-only suggestion menu is replaced by the single action.

## Parameters and native results

Numbers are explicit millimetres, including in inch-display documents. Parameter
names, units and arithmetic expressions are evaluated by SolidCraft. Explicit
thread length and lead-depth expressions remain in native features and recompute
when their parameters change. Diameter, pitch and clearance are snapshots at Run;
the native designation is a fixed string, so those changes require recreating the
plugin operation. `auto` values are calculated at Run.

Internal lead-ins use a target-body conical cut; external lead-ins use the native
thread tip. The original face endpoints are resolved exactly before edits. A
verified adjacent planar opening is required for an internal lead-in. This
version fixes the 0.2.0 false 'ambiguous cylinder boundary labels' refusal caused
by pipes embedded in fillet/chamfer face names. Complete current names are matched
without splitting their contents. Genuine ambiguity and blind floors remain
refused, with the complete invocation rolled back.

Guest permissions remain limited to the exact manifest command grants. No file,
network, clock or sensitive command-group access is requested. Native CAD limits
and boolean/offset refusals still apply; no partial target edits are committed.

## Build

Requires Rust, `wasm32-unknown-unknown`, Python3 and `wasm-tools`:

```sh
rustup target add wasm32-unknown-unknown
cargo test --locked
./build.sh
```

`WASM_TOOLS=/path/to/wasm-tools` overrides the executable. The package contains
complete source, lockfile, host WIT and licence texts under `source/`. Its manifest
is named `source/plugin-manifest.json` because the installer accepts exactly one
`plugin.json`; `build.sh` restores the source manifest filename on extraction.
See the verification report and evidence for actual host and GUI tests.
