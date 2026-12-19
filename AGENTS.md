# Agent handover: Printable Threads

## Scope and first actions

This repository is the development home of independent SolidCraft desktop command
plugins. **Printable Threads** (imported release **0.3.0** for **SolidCraft 0.42.0**; current
source **0.4.0** for **SolidCraft 0.67.0+**, see "Port to SolidCraft 0.67" below) is described by
most of this file. **STL2SKETCH** (`plugins/stl2sketch/`, 0.1.1, targeting
SolidCraft **0.67.0+**) and **Hole Plugs** (`plugins/hole-plugs/`, 0.1.2, 0.67.0+) have their
own sections near the end. The user explicitly excluded the
separate Texture Displacement project: do not import its source, artifacts, converter or
dependencies.

Read this file, the repository README, `plugins/printable-threads/README.md`,
`GUIDE.md`, `CHANGELOG.md` and `TEST-REPORT.md` before modifying behavior.
Inspect `git status` and preserve existing edits. Read the actual Rust implementation
and manifest rather than relying on this handover alone. Chat replies to the user should
normally be German. Everything written into the repository or onto GitHub is English: README
and new docs, commit messages, PR titles and descriptions, release titles and release notes,
code identifiers and comments (user rule since 2026-12-17). The former German guides were
translated to `GUIDE.md` and `TEST-REPORT.md`; do not add German docs again. Historical
`evidence/` files and archived release ZIPs stay unchanged.

The repository was initially empty. Source, WIT, examples, historical tests and the
original package were recovered from the previously published 0.3.0 ZIP. The original
ZIP SHA-256 is:

`b6d33cf183baebf5ce216638f56e1055f71c5fa5d8a9bfd03603cc7904e05fe6`

The imported host source reference is tag `v0.42.0`, commit
`1b1e940cc48e4d1d5d01971a4be20e2e55647066`, from
https://github.com/tangency-labs/solidcraft . When investigating API changes, inspect
that exact version first and consult `docs/plugins.md`, `docs/plugin-runtime.md`,
`docs/plugin-test-guide.md` if present, plus `crates/craft-plugin/wit/plugin.wit`.
Follow any upstream AGENTS.md when working inside a SolidCraft checkout; those
upstream contribution checks are not commands supplied by this standalone repo.

## User context and established behavior

The user prints PLA using FDM under CachyOS/Linux. Identical parts have an external
thread below and an internal thread above, and are printed with horizontal thread
axes. M60×3 with 0.25 mm internal radial clearance assembled, but felt stiff;
**0.35 mm internal radial clearance was reported to work very well**. This is measured
user feedback for that setup, not a universal fit guarantee. External default
clearance stays zero. At 0.35 mm radial, diametral increase is 0.70 mm.

The user requested arbitrary metric sizes, optional lead-in, multiple selected
cylinders, parameter inputs, explicit start ends, automatic sizing, one unified action
and matching mixed internal/external selections. Version 0.3 addresses these within
host limits. Defaults remain M60×3, length20, internal clearance0.35, external0;
read `plugin.json` for authoritative defaults and field order.

- One manifest entry: **thread**, displayed as **Printable thread**.
- Select cylindrical **faces**, not just bodies; one invocation can process multiple
  faces, including bores and shafts on one body. Targets share nominal/pitch inputs
  but use separate internal/external clearances.
- Limited length must start at the requested end, independently for each cylinder.
  For depths20 and5 with length5, Top yields the top5mm on both.
- Top is the end with larger world Z when the axis has a Z component; for horizontal
  axes use larger Y, then X. Bottom is opposite. Axis sign must not change this.
  Picked end uses the selected point. External start override allows female Top and
  male Bottom on the same part.
- Auto computes at Run. Since 0.4.0 the dialog hook also writes the Auto values into the open
  (greyed-out) fields, and Manual gets face-based editable defaults; Run still recomputes. For M60, ISO coarse pitch
  is **5.5 mm**, not3. Preserve Manual/Pitch3 for the user's M60×3 case.
- A smooth cylinder cannot reveal an intended fine pitch. A tap-drill hole does not
  uniquely identify its intended nominal thread. Describe auto values as suggestions.
- Mixed auto groups use external cylinder diameter as the common nominal reference. Since 0.4.0
  a group only forms when all shafts share one diameter and every hole mates
  (`dialog::mates`: 75–102 % of it); other mixed picks are sized per face instead of failing.
- Do not silently drop an explicitly entered thread length in Auto mode.

## Code map

`plugins/printable-threads/` is the Rust crate and canonical plugin source.

- `plugin.json`: canonical runtime manifest, input schema, command grants and budgets.
- `src/lib.rs`: host orchestration, selection, start ends, side detection and native
  feature construction; WASM guest adapter is conditionally compiled here.
- `src/inputs.rs`: numeric mm handling, expression evaluation and expression retention.
- `src/coarse.rs`: metric size/pitch suggestions and empirical clearance start rules.
- `src/mouth.rs`: full boundary-label matching and analytic opening/lead-in checks.
- `tests/contract.rs`: mocked host/behavior contracts; unit tests also live in modules.
- `tests/host/`: portable copies of native host test runners; `harness.py` owns isolated
  MCP sessions. Some auxiliary saved-design checks are fixture-specific: inspect them
  before invocation rather than assuming every historical script is a general runner.
- `wit/plugin.wit`: upstream WIT with its MIT/Apache notices; do not casually edit it.
- `examples/`: real saved SolidCraft designs, including different-depth and mixed cases.
- `evidence/`: imported historical reports, JSON transcripts and screenshots. Treat
  these as historical records, not fresh results from a later build. Old absolute paths
  are expected here and should not become dependencies of new scripts.
- `scripts/`: package builder, dependency licence collection, checks and archive identity.
- `releases/0.3.0/`: byte-for-byte original published ZIP and checksum. Never overwrite
  historical archives during a development build.

## Native geometry and parameter contracts

The plugin calls native commands; do not replace modeled thread geometry with a
cosmetic feature or a dimension calculator. Internal clearance is implemented through
an effective metric designation with the same pitch and a radially shifted profile,
not by merely increasing the pilot hole. Native threading can narrow a pilot hole to
its minor diameter, so a larger starting hole alone proves nothing about flank clearance.
Read the actual implementation before adjusting effective designations or external
blank preparation. Verify radius/diameter factors carefully.

Internal/external side detection uses a temporary nonmodeled native thread probe and
its `ThreadInfo.internal`, then deletes the probe. No detection feature may survive a
successful operation. The final feature must explicitly be modeled.

Numeric text inputs use explicit millimetres, independent of display units. Expressions
are evaluated through `expr.evaluate`. Explicit length and lead-in depth retain native
expressions where supported and can recompute. Diameter, pitch and clearance are
resolved at invocation and encoded in fixed native designations: they do not become
independently linked user parameters. Do not promise full parametric binding.

Use exact analytic geometry for BRep modeling decisions. Display mesh centroids,
areas and normals are not reliable substitutes for exact face surfaces/openings.
Reject unsupported placed assembly selections rather than confusing local and world
coordinates. Do not weaken existing guards merely to make a failing test pass.

## Lead-in regression: preserve the fix

The reported error was: `The cylinder boundary labels are ambiguous in this body;
no lead-in was cut.` Valid bodies with a chamfer or fillet at another end reproduced it.

Face names can contain **literal pipes**, nested `blend(...)`, legacy blend names,
Unicode and suffix-like text. Never parse incident faces using a naive `split('|')`.
Match complete current face names as opaque strings against the full edge label;
accept only a unique complete combination. Test the complete raw label before
stripping a genuine `~number` edge-piece suffix. Genuine duplicate labels remain
ambiguous and must be rejected.

A geometrically free opening is still required. A blind-hole floor is not a lead-in
mouth just because another remote face shares its plane. Preserve the blind-floor
regression and transaction rollback. Optional cone lead-in must produce the expected
analytic45-degree geometry, at the chosen start, without damaging unrelated material.

## Host API, runtime and safety invariants

Target WIT since 0.4.0: `craft:plugin@0.2.0`, world `command-dialog-plugin`; capabilities
`commands@0.2`, `dialog@0.1`, `user-storage@0.1` (0.3.0 used `craft:plugin@0.1.0`).
The artifact must be a **WebAssembly component**, not a raw core wasm, Python script,
DLL or native executable. No WASI/network/process fallback exists.

Manifest command grants are exact IDs. Add only commands actually needed. SolidCraft 0.42
had no dialog callback; 0.67's `dialog@0.1` hook (`dialog_hook: true`, export
`dialog-provider.update-fields`) is read-only (no edit commands, 250 ms, 10M fuel, 16 MiB) and may
only patch visible/enabled/choices/default/value/hint of existing fields. Even entries without
slots can appear in the host menu; keep the unified single entry.

Each edit invocation runs in a scratch transaction and must yield one Undo step.
Any host refusal can poison the transaction even if guest code catches the error.
Do not use intentionally failing host calls as recoverable probing. Validate ahead of
mutations where practical. Respect cancellation, manifest budgets, bounded input sizes
and current error handling. Production Rust must not introduce unwrap/expect/panic or
unsafe code; return typed errors. No secrets, tokens, private keys or local auth files
belong in source, artifacts or logs.

Installer invariant: **exactly one file named plugin.json in the whole ZIP**. Bundled
source uses `plugin-manifest.json` instead. Manifest/module changes alter approval hash;
reinspect/reapprove the package in the actual host. Static UI discovery may cache entry
schemas: reopen Plugins or restart the app after an update before diagnosing stale forms.

## Development and validation

From the repository root:

```sh
bash tools/bootstrap.sh
cd plugins/printable-threads
bash scripts/check.sh
bash build.sh
```

Setup requires Rust/rustup already installed, Python3 and Git. It adds the wasm target,
rustfmt, clippy and installs wasm-tools1.263.0 if absent. Original build metadata records
Rust1.100.0 and wit-bindgen0.46.0. Cargo.lock is committed. A later compiler may produce
a different valid binary; never claim historical byte identity without checking it.
`WASM_TOOLS` and `CARGO_TARGET_DIR` are supported by the build. Do not repurpose HOME.

`check.sh` runs formatting, the40 original Rust tests, strict Clippy and original ZIP
verification. CI additionally builds/validates the WASM component and uploads a ZIP build artifact. CI does not currently run a graphical
SolidCraft instance or CAD host tests, and does not claim release deployment.

For actual CAD validation of 0.4.0+ use the official 0.67.0+ `solidcraft-cli` (it is in the
release `.deb`: `dpkg-deb -x solidcraft-linux-x86_64.deb x`, then `x/usr/bin/solidcraft-cli`):

```sh
bash build.sh
SOLIDCRAFT_CLI=/absolute/path/solidcraft-cli bash scripts/cli-test.sh [--out DIR]
```

Cases are `cli-tests/*.json` (kept out of the ZIP); their `.sc` designs are rebuilt with
`solidcraft-cli run scripts/fixtures/<name>.json --param-check strict --save cli-tests/<name>.sc`.
`tools/test-host.sh` and `tests/host/` are the 0.42-era Python harness, kept as history.
Do not overwrite archived evidence with newly generated logs.

For geometry changes cover native modeled features, effective diameter and unchanged
pitch, multiple depths with length5/Top/Bottom, reversed/horizontal axes, mixed inner/
outer targets on separate and shared bodies, lead-in blends and blind-floor refusal,
parameter persistence where supported, closed bodies, one Undo/Redo and rollback.
Run installation, dialog selection and saved-file reopening in a real desktop host for
release candidates when available. Clearly separate mocked Rust tests, headless native
CAD checks, GUI checks and actual physical print feedback. The original report records
40 Rust tests,14 flow checks and6 targeted checks; not every historical scenario used
the same intermediate binary. New behavior has no physical print validation unless the
user supplies it.

## Port to SolidCraft 0.67 (Printable Threads 0.4.0)

- 0.3.0 fails on 0.67: `solid.thread` refuses `form` ("give `series`"); without it the series
  follows the designation (`M60.7x3` resolves as `iso_metric_fine`, custom sizes work). The
  catalogue also refuses float noise, so designations go through `designation()` (6 decimals).
- `timeline.redefine` keeps the created feature's name; the final name is passed at creation.
- Native `solid.thread` now has `clearance` (radial, whole profile), `tip`/chamfer for holes too,
  `offset`, `to_bottom`, multi-face `faces`. Verified on 0.67: plugin M60.7x3 internal equals
  native M60x3 `clearance: 0.35` to the last digit of volume. The plugin still uses its own
  effective designation and cone lead-in (unchanged, print-verified geometry); switching to the
  native options is possible future work and needs its own verification.
- Nikki asked (2026-12-17) for every diameter to work and for the dialog to set itself up from
  the pick: `coarse_pitch_for` gives non-catalogue sizes the next smaller size's coarse pitch
  (>64: 6, >=150: 8); Manual hook defaults = face diameter + remembered pitch per diameter
  (`pitch_by_diameter`), 60 mm seeded with 3. Hook side detection classifies points 2% of r
  (0.001..0.05 mm) inside/outside the exact cylinder at mid-height, because GUI picks can lie
  off the exact surface ("could not tell which side" in 0.4.0's first build).
- Faces come from the `faces` selection field (`select.set` then the old `selection.get` path).
  The hook tells sides with `inspect.classify_points` (normal vs. radial), read-only; Run still
  uses the native thread probe. Remembered settings: user-storage key `last_settings`.
- Each face costs about 11 host calls with lead-in; the default host ceiling is 256 calls, so
  very large selections can hit it (same as 0.3.0).
- Verified 2026-12-17: 7 `plugin test` cases on solidcraft-cli 0.67.0, and a headless `plugin.run`
  in the user's SolidCraft (M60x3 pair, same volume as the CLI). Not yet verified: the live
  dialog in the GUI (picking, hook hints, Auto prefill) and a new physical print.

## STL2SKETCH (plugins/stl2sketch)

Own crate `solidcraft-stl2sketch`, entry `sketch-from-face` (slot label "STL to sketch").
Manifest uses `min_host_version` 0.67.0, a `x-solidcraft-selection` face field, `unit: "mm"`
section depth. Entry names must be lowercase/digits/dashes; command entries may not carry an
entry `label` (0.67 parser refuses it): put labels on slots. Feature names are unique per
design, so the plugin picks `STL2SKETCH <body>`, then ` 2`, ` 3`; a taken typed name is refused
before any change. Mesh bodies expose one face (index 0, `exact: false`): SolidCraft cannot
sketch on them, `inspect.classify_points` refuses them and `model.mesh` stops at 16384
triangles. The plugin therefore probes with three temporary sketches through the pick
(generic normals), uses `sketch.fit_curves_to_section` to get the section line through the
pick in each (two give the normal, the third checks flatness), tells material side by an
even-odd test in the first section, then fits the section `inset` below the side and moves it
with `sketch.replace` into a sketch exactly on the side (normal outward). Probes and the
section sketch are deleted. Sections follow occurrence placement (world coordinates), checked
on a moved, ungrounded component in 0.67. Validate manifests with upstream
`craft_plugin::parse_manifest_for_version(.., "solidcraft", "0.67.0")`.

## Hole Plugs (plugins/hole-plugs)

Own crate `solidcraft-hole-plugs`, entry `plugs-for-holes` (slot label "Hole plugs"), WIT 0.1 /
`commands@0.1` like STL2SKETCH. Requested by Nikki 2026-12-19 for an STL front panel with ~100
round vent holes: bodies that fit the holes with a clearance option. No native SolidCraft
command does this in one step (manual route: STL to sketch, Offset the hole circles, Extrude
as New Body; Boundary Fill refuses mesh tools).

- Side plane: exact planar faces from `model.faces` (plane_normal outward, `point` on the face;
  GUI picks on Nikki's B-rep lay 0.06-0.17 mm off the face and failed the probes). Meshes: the
  STL2SKETCH probe method, normal from the two longest probe stretches, flatness 0.02.
- Holes: section 0.05 mm below the side; loops come from `sketch.inspect` `profiles` (outer
  `curves` + `holes`); hole = parity just inside the loop differs from parity at the pick (works
  when the outer outline doesn't close, as on Nikki's Body1). Slivers/narrow loops are dropped
  (area < 1, 2A/P or neck width vs clearance) because a failing `sketch.offset` aborts the run.
- Plug outlines from a 2nd section at half the shallowest depth, then d/4, 2, 1, 0.6, 0.45 ...
  0.1 mm until every hole matches: on Nikki's server_front Body1 (0.68) the fit drops all lines
  deeper than its 0.5 mm edge fillet, so 0.45 mm wins there.
- Depth: holes grouped into rows along sketch x or columns along y (fewer wins), one
  perpendicular section per row (plane x_dir = row direction, y_dir = side normal). Blind: the
  shallowest first crossing below the side of three lines down the hole; through: wall
  thickness beside the hole. Max 30 rows (5 host calls each, default ceiling 256 calls).
- Plug sketch on the side via `sketch.replace` from the section; other curves deleted.
  `sketch.offset` with `distance` = parameter name `plug_clearance` (new design parameter):
  all circles in one call (positive distance goes inward on fitted circles, verified after by
  radius), other loops one call each with `side` = interior point. Extrude
  `profiles: [{curves: offset ids}]`, `direction: negative`, `distance2` = stick-out,
  `touching: separate|one_body`. A second extrude with an existing `body_name` falls back to
  `Body1`, so each extrude gets a free `Plug`/`Plug (n)` name from the document's bodies.
- First GUI test by Nikki on 0.1.0's first build failed (off-face pick on Body1; outer outline
  open). Fixed in the same PR and re-checked on her server_front.sc headless: Body1 front gives
  2 bay inserts 196 mm long, the STL front 93 vent plugs + bays.
- Later GUI tests on her current design (Body1 front without fillets): `sketch.offset` needs a
  loop's curves in profile order AND sharing point ids. `fit_curves_to_section` near the face
  gives shared ids, but deeper sections (e.g. 98 mm in) give each curve its own end points, so
  the offset makes separate sides and no closed region. Outline candidates are therefore only
  accepted when non-circle loops are `connected` (every end id used exactly twice); 0.1.2.
- 2026-12-19: Nikki confirmed 0.1.2 works in the GUI on her current design; released as
  hole-plugs-v0.1.2. Not yet verified in print.
- Verified 2026-12-19: 8 `plugin test` cases on solidcraft-cli 0.67.0 and 0.68.0 (mesh and
  solid panels, staggered rows, through hole, slot, hexagons, picks, manual depth, refusals);
  changing `plug_clearance` rebuilds the plugs. Not yet verified in the GUI or in print.

## Packaging, delivery and future work

`build.sh` compiles the core guest, wraps/validates it with wasm-tools, gathers licences
and builds a ZIP under dist. The repository packager now includes portable tools and
normalizes ZIP metadata; regenerated packages intentionally differ from the original
release. Keep `releases/0.3.0` immutable. Bump versions consistently in Cargo.toml,
Cargo.lock, plugin.json and docs for future releases; add a new versioned archive and
checksum rather than silently replacing an old download. Include source and licences.

The user previously confirmed downloads from this existing private Site work:
https://solidcraft-printable-threads-download.mapletoffee4.chatgpt.site/
Preserve its existing audience and historical versions. The Site is a separate deployment;
GitHub commits do not publish it. Do not commit Site credentials or copy unrelated Site
content into this repository. Do not change visibility/sharing without user instruction.

Do not claim general parametric D/P binding or a universally calculated print fit. Useful future work can target those explicit host limitations, additional measured
print presets and broader assembly support, with source evidence and reproducible tests.
Keep changes focused; state what changed, how verified and which limits remain. User
instructions supersede this handover. This is a repository AGENTS.md, not the user's
global Codex personalization setting.
