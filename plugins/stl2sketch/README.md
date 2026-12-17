# STL2SKETCH for SolidCraft

Turns a flat side of an imported STL (mesh body) into a sketch on that side, so you can model
onto the STL: extrude, cut, draw further geometry. German guide: [ANLEITUNG-DE.md](ANLEITUNG-DE.md).

- Entry: **STL to sketch** (`solidcraft-stl2sketch.sketch-from-face`), Model tab › Plugins.
- Requires SolidCraft **0.67.0** or later (selection fields, `sketch.fit_curves_to_section`,
  `sketch.replace`). WIT `craft:plugin@0.1.0`, capability `commands@0.1`.
- Inputs: `face` (one face pick), `name` (optional), `inset` (section depth, mm, default 0.02).

## How it works

A mesh body has no exact faces; SolidCraft refuses to sketch on one. The plugin

1. cuts the mesh with three temporary probe planes through the picked point and reads the
   section line through it in each; two give the side's normal, the third checks that the
   spot is flat. A step along the normal in the first section tells material from air, so the
   normal points outwards. Axis-parallel normals are snapped exactly;
2. cuts the body `inset` below the side with `sketch.fit_curves_to_section` (lines and arcs);
3. creates the result sketch exactly on the side and fills it from that section with
   `sketch.replace`, then deletes the temporary sketches.

The whole run is one Undo step. On a solid (B-rep) body a flat face is sketched on natively.

## Limits

- The outline is the body's *section* just under the side. For walls perpendicular to the side
  it equals the side's outline; drafts or chamfers shift it by about `inset`.
- Everything of the body in that plane appears, also other regions that are not the picked side.
- The fitted curves are plain sketch geometry, not linked to the STL; they do not update.
- Picks very close to an edge or on curved areas are refused (pick near the middle of a side).

## Build and check

```sh
bash ../../tools/bootstrap.sh
bash scripts/check.sh
bash build.sh          # dist/solidcraft-stl2sketch-<version>.zip
```
