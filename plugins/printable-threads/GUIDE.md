# Printable Threads 0.3.0 for SolidCraft 0.42.0

## Install

Download the ZIP from the release (or the existing download page) and install it in SolidCraft
via **Plugins → Install plugin…**. Replace the existing version and restart SolidCraft once
afterwards. Existing thread features keep their values.

## One menu entry for internal and external

1. Select one or more cylindrical faces, up to 32. Mixed internal and external faces are
   possible.
2. Open **Printable thread**. The native CAD evaluator detects the side of each face
   automatically.
3. Set nominal size, pitch, length and clearance; choose the start end explicitly.
4. Optionally enable the 45° lead-in, then **Run**.

All target operations belong to one shared Undo step. An error also rolls back target
operations of this run that were already computed.

## Start with bores of different depths

**Start end = Top** is now the default. For vertical cylinders that is the end with the higher
world Z coordinate. Bottom picks the other end. Picked end uses the end closer to the click
point, as before.

With a horizontal axis the higher Y coordinate is used; with an axis that is also perpendicular
to Y, the higher X coordinate. The definition does not depend on the sign of the internally
stored cylinder axis.

Example: cylinders from Z=0 to 20 and from Z=0 to 5, thread length 5 each:

| Start | Long cylinder | Short cylinder |
|---|---|---|
| Top | Z=15 to 20 | Z=0 to 5 |
| Bottom | Z=0 to 5 | Z=0 to 5 |

If instead both bores open at Z=20 and are 20 and 5 mm deep, both Top threads lie at Z=15 to 20.
The click point must not reverse the explicit Top/Bottom choice.

**External start override** can set a different end for external threads. For a part with an
internal thread on top and an external thread at the bottom:

- **Start end: Top**
- **External start override: Bottom**

With a lead-in the chosen end must be open/free. A blind-hole floor is still refused. Without a
lead-in, Bottom can also create a limited thread at the lower end, as far as the native thread
command allows the geometry.

## Matching internal and external threads

In a mixed selection the nominal size and pitch are shared. The clearance values are separate:

| Field | The tested M60×3 case |
|---|---|
| Sizing mode | Manual |
| Nominal diameter | `60` |
| Pitch | `3` |
| Thread length | desired length, e.g. `5` or `20` |
| Internal radial clearance | `0.35` |
| External radial clearance | `0` |

The result is **M60.7x3** internal and **M60x3** external, matching the tested extra radial
clearance. With `diameter=auto` in a mixed selection, the shared nominal diameter is taken from
the external cylinder. That way a smaller tap-drill bore can belong to the same nominal thread.
Several external reference diameters must agree; a mixed group is meant for one shared nominal
size.

## Automatic values in the main dialog

**Sizing mode = Auto** computes nominal diameter, coarse pitch and clearance when you click Run.
**Thread length stays as entered**, so a limit of 5 mm is possible in Auto mode too.
`length=auto` uses the whole face. In Manual, individual size fields can still contain `auto`.

Important: a real **Auto button that pre-fills the already open dialog is not possible with the
SolidCraft 0.42.0 plugin API**. Guest code only starts on Run; field callbacks or a custom plugin
UI are missing. Auto mode is a supported alternative, but it does not pre-fill. That would need
an extension of SolidCraft itself.

The intended pitch cannot be detected from smooth faces. Auto uses an ISO coarse pitch.
**M60 gives 5.5 mm; for M60×3 use Manual with pitch `3`.** For a purely internal selection,
automatic diameter selection assumes a nominal starting size; otherwise the intent behind a
tap-drill bore is unknown.

The automatic internal clearance starts at 0.35 mm and is limited to half the radial profile
depth for small pitches. It is a geometrically limited PLA starting value, not a guaranteed
print fit. Physically tested so far are only M60×3 PLA parts with horizontal print axes.

## Parameters and expressions

All text size fields accept numbers in mm, parameters or length expressions, for example
`ThreadLength`, `ThreadLength / 2` or `0.35 mm` (decimal point).

- Explicit length and lead-in depth stay natively linked and recompute when parameters change.
- Diameter, pitch and clearance are evaluated at Run. The native thread designation is fixed
  afterwards; recreate this operation to change them.
- Auto values are created at Run and are not a permanent sizing rule either.

## Fixed lead-in error

0.2.0 could wrongly report on bodies with chamfers/fillets that the cylinder boundary names were
ambiguous. Internal blend names contain `|` themselves, and that content was split incorrectly.
0.3.0 takes complete current names into account. The opening check stays active; genuine
ambiguity and blind ends are not accepted unchecked.
