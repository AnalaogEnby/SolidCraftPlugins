# Printable Threads 0.3.0 – Test report

Tested with the unmodified official Linux x86_64 binaries of SolidCraft **0.42.0**, source tag
`v0.42.0`, commit `1b1e940cc48e4d1d5d01971a4be20e2e55647066`. The release remains an installable
WASM component with host WIT `craft:plugin@0.1.0` and capability `commands@0.1`. Final native
geometry is created by SolidCraft.

## Fixed lead-in refusal

The reported message was reproduced on real CAD geometry: a ring with a valid flat upper bore
mouth and a fillet or chamfer at the lower bore edge. All current face labels were unique. Blend
face names themselves contain a `|`, for example `F3:blend(F1:bottom|F2:side)`. The previous code
split the whole edge name at every `|`, created face fragments that did not exist and wrongly
reported ambiguity.

The fix treats current complete face names as undivided identifiers. An edge assignment is only
accepted if exactly one complete combination of current face names matches. Unicode, nested
blend names, older blend spellings and numbered edges are preserved. A complete raw name is
checked before a `~number` edge suffix is stripped. Genuinely ambiguous assignments are still
refused. The geometric opening check then still uses analytic plane values, not mesh normals or
mesh centroids.

Reproduction and regression tests confirm: an upper entry with a lower fillet/chamfer works; a
blind-hole floor with a remote coplanar step is still fully rolled back. On success both
variants leave exactly one modeled thread feature and the associated cone feature. The cone
surface is analytically 45°.

## Start end with different depths

The new main dialog has **Top**, **Bottom** and **Picked end**. Top/Bottom are determined from
world coordinates and the exact complete cylinder extent, independent of the sign of the
internally stored axis. For a non-horizontal axis Z is used, otherwise Y, then X. Picked end keeps
the old closest-to-click logic. The chosen end is passed explicitly to the native command via
`from`.

Real host checks with length 5 mm and click points at the bottom:

| Starting geometry | Top | Bottom |
|---|---|---|
| Cylinder Z=0..20 | Thread Z=15..20 | Thread Z=0..5 |
| Cylinder Z=0..5 | Thread Z=0..5 | Thread Z=0..5 |
| Two holes opening at Z=20, depths 20/5 | Both threads Z=15..20 | Long Z=0..5, short Z=15..20 |

Axes with reversed native Z sign, a horizontal X axis and a negative Y axis were also checked
against the resulting world coordinates. `External start override` allows a different end for
external targets in a mixed selection; internal Top / external Bottom with lead-in on a shared
body was checked.

## One action with automatic side detection

The manifest contains exactly one entry `thread`, shown as **Printable thread**. SolidCraft
0.42.0 would also show entries without a menu slot in the plugin menu; the earlier separate
manifest entries were therefore replaced.

Internal/external detection comes from the native `ThreadInfo.internal` of a short-lived cosmetic
probe at the actual cylinder diameter. This probe cuts no geometry and is deleted from the
timeline again. Mixed internal/external selections in one run are supported this way.

A mixed group uses shared nominal size and pitch and separate radial clearances. With automatic
diameter, the selected external cylinders serve as the shared nominal reference. This was
checked with a Ø10.2 mm bore and a Ø12 mm shaft: M12.7×1.75 internal and M12×1.75 external.
Several different external reference diameters in a mixed group are refused instead of creating
mismatched partners. The combined clearance must also not remove the radial engagement entirely.

All targets are processed in one host transaction. Undo/Redo, closed bodies, native modeled
definitions, selection cleanup and error rollback were checked.

## Auto in the dialog: a concrete host limit

**A real Auto button that writes values into the already open dialog is not available in the
SolidCraft 0.42.0 plugin API.** The WIT has no UI interface or field callbacks. The native form
implementation only knows numbers, integers, text, checkboxes and fixed choice lists. Fields are
built from static manifest defaults when the dialog opens. Guest code only runs on Run; results
are not written back into the form inputs.

Evidence: `crates/craft-plugin/wit/plugin.wit:1–54`, `crates/ui-egui/src/plugin_menu.rs:89–174`,
`:593–644` and `:685–692`. A real host test refuses `ui@0.1` with "needs ui 0.1, which this
version of SolidCraft does not have". A manifest `actions` declaration is refused as well.

0.3.0 therefore offers **Sizing mode = Auto** as the supported alternative: nominal size, coarse
pitch and clearance are computed at Run. **An explicit length input is kept.** The final
component was checked with both Auto + length 5 and Auto + `length=auto`. There is no fake
auto-prefill button. A real one would require extending the SolidCraft host.

For M60 the automatic ISO coarse pitch suggests 5.5 mm. For the tested fine-thread case M60×3,
use Manual with pitch 3. A smooth cylinder does not reveal an intended fine pitch. The automatic
internal clearance is the empirical 0.35 mm starting value, limited to half the native radial
profile depth for small pitches. No universal physical fit is derived from it.

## Parameters

Numeric text values are treated explicitly as mm. Parameters and length expressions remain
possible. Explicit length and lead-in depth stay native expressions and can recompute
automatically. Diameter, pitch and clearance are evaluated at Run and stored as a fixed thread
designation; changing them later requires a new plugin operation. The native thread feature
definition has no separate D/P expressions. This limit was already checked against source code
and real recomputes in 0.2 and is unchanged.

## Validation and evidence

- **40 Rust tests**, including complete face names, start selection with axis signs, the shared
  action, separate clearances and keeping an explicit length in Auto mode; format check and
  Clippy with `-D warnings` passed.
- **14 complete runtime checks** of the new flow plus **6 targeted checks of the final component**
  after the locally scoped fix "Auto keeps explicit length". The respective build evidence is
  stored separately. Sizes, Top/Bottom/Picked, several depths, axis signs, mixed partners, shared
  body, lead-in, blend regression, blind floor and rollback were checked with real CAD features.
- Additional reproduced tests of the original error in 0.2.0 and its local fix state 0.2.1. 0.2.1
  was tested as an intermediate state and not released separately; the fix is part of 0.3.
- **Running native GUI**: exactly one ribbon/menu entry; mixed internal/external selection,
  length 5, internal Top / external Bottom and both lead-ins run through the dialog. One closed
  body, one shared Undo step, then saved as a native `.sc` file. GUI volume
  120073.4641646727 mm³.
- Final package checked through the installer after adding the documentation. Component and
  manifest are the verified bytes; versions 0.1.0 and 0.2.0 stay archived unchanged.

Raw data, screenshots and reproducible scripts are under `evidence/`, native examples under
`examples/`. Tested on the official Linux binary with an isolated profile and software rendering,
not on the user's CachyOS machine. No new physical test print of the lead-in was made. Native
kernel and runtime limits can still refuse a run; no partial changes of that run are kept then.
