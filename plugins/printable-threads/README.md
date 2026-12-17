# Printable Threads 0.4.0

Independent native-command plugin for SolidCraft **0.67.0 or later** (desktop). It
uses one menu/ribbon action, detects each picked cylindrical face as internal or
external, and produces native modeled right-hand metric threads. Version 0.3.0 was
built for SolidCraft 0.42.0 and fails on 0.67, whose Thread command no longer takes
the `form` input; 0.4.0 is the port to the current plugin API.

## Install

Download the versioned ZIP from the GitHub release. Choose **Plugins >
Install plugin...**, replace the installed package, then restart SolidCraft once
to refresh any open/cached plugin forms. Existing native features keep their values.

## One dialog

Open **Printable thread** and pick 1–32 cylindrical faces on source parts in the
**Cylindrical faces** field (faces selected before opening the dialog are taken
over). At Run the plugin detects each side through the native evaluator, not a
diameter or surface-normal guess. Mixed internal/external selections are supported
in one atomic transaction and one Undo step.

While the dialog is open, a read-only dialog hook (`dialog@0.1`) shows under the
faces field which picks are internal and which external, greys out the clearance
and start fields that do not apply to the picked sides, and in Auto mode writes the
computed diameter, pitch and clearance into the open fields. The hook never edits
the design; Run computes everything again with the same rules.

| Input | Meaning |
|---|---|
| Sizing mode: Manual | Use the fields below. Each scalar field can also contain `auto`. |
| Cylindrical faces | 1–32 picked faces: holes, shafts or both. |
| Sizing mode: Manual | The picks fill diameter, pitch and clearance as editable suggestions (see below). |
| Sizing mode: Auto | Fill nominal diameter, coarse pitch and clearance from the picks in the open dialog (greyed out), and compute them again at Run. Thread length remains as entered. |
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

Holes and shafts picked together form a **matching group** when all shafts have
one diameter and every hole could take that thread (hole between 75 % and 102 % of
the shaft diameter). A group shares nominal diameter and pitch; with
`diameter=auto` the shared size comes from the shaft, so a tap-drill-sized bore
does not become the wrong nominal size. Picks that are no such group (a 67 mm
shaft and a 35 mm hole of another part, or shafts of different sizes) are
threaded each on its own size.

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

## Any diameter, set up from the pick

Every diameter works. Catalogue sizes take their ISO coarse pitch (M20 → 2.5 mm).
Any other size keeps its measured diameter and takes the coarse pitch of the next
smaller catalogue size (Ø35 → M35x3.5, Ø67 → M67x6); below M1 the pitch is
0.25 mm, above 64 mm 6 mm and from 150 mm 8 mm. This is a rule for printable
proportions, not a claim that the size is standardised.

As soon as faces are picked, the dialog sets itself up (SolidCraft 0.67's dialog
hook; 0.42 had none, so 0.3.0 only computed Auto at Run):

- **Manual** fills the fields as editable suggestions: nominal diameter from the
  picked cylinder (in a mixed group from the external one), pitch = your last
  Manual pitch for that diameter, else 3 mm for 60 mm (the print-tested M60x3),
  else the coarse pitch above. For small pitches the internal clearance is capped
  at half the profile depth. A field you typed in keeps your value.
- **Auto** shows the values Run will use in greyed-out fields (for example `20`,
  `2.5`, `0.35` for a 20 mm shaft and hole).
- When separate picks differ in size, diameter and pitch say `auto` and each
  cylinder is sized on its own at Run.

Auto values remain suggestions from a smooth cylinder, as described above.

## Remembered settings

After a successful run the plugin stores start, external start, thread length,
lead-in and lead-in depth, and in Manual mode both clearances, with
`user-storage@0.1`. The next dialog starts from them; edited fields always win.
They are kept per user in SolidCraft's settings folder, never in a design, and
writing them adds no Undo step. Scripts and agent calls that leave one of these
inputs out get the remembered value too; inputs they supply are used as given.
Manual runs also remember the pitch per nominal diameter (up to 64 sizes), which
the next pick of that size suggests. Diameter and sizing mode are not remembered.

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

Guest permissions remain limited to the exact manifest command grants (0.4.0 adds
`inspect.classify_points` for the dialog hook). No file, network, clock or sensitive
command-group access is requested. Capabilities: `commands@0.2`, `dialog@0.1`,
`user-storage@0.1`; `min_host_version` is 0.67.0. Native CAD limits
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

Host tests: `SOLIDCRAFT_CLI=/path/to/solidcraft-cli bash scripts/cli-test.sh` runs
`cli-tests/*.json` through `solidcraft-cli plugin test` on the real host. The cases
are kept out of the release ZIP. The German report and `evidence/` describe the
0.3.0 tests on SolidCraft 0.42.
