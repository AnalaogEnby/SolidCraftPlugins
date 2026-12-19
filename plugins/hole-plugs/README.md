# Hole Plugs for SolidCraft

Makes new bodies that fit the holes of a part, smaller by a radial clearance so they can be
printed and pushed in. Works on imported STL meshes and on solid bodies. User guide:
[GUIDE.md](GUIDE.md).

- Entry: **Hole plugs** (`solidcraft-hole-plugs.plugs-for-holes`), Model tab › Plugins.
- Requires SolidCraft **0.67.0** or later (tested on 0.67.0 and 0.68.0). WIT
  `craft:plugin@0.1.0`, capability `commands@0.1`.
- Inputs: `face` (the flat side the holes open into), `holes` (optional picks inside holes),
  `clearance` (mm per side, default 0.2), `depth` (0 = measure), `bottom_gap`, `stick_out`,
  `one_body`, `name`, `inset` (section depth, default 0.05 mm).

## How it works

1. Like STL2SKETCH, three temporary probe sections through the pick give the side's plane and
   its outward normal (mesh bodies have no exact faces to read it from).
2. `sketch.fit_curves_to_section` cuts the body `inset` below the side. Every closed outline
   inside an odd number of other outlines bounds a hole. Hole picks, if given, keep only the
   holes they land in (inside, or within 0.5 mm of the outline).
3. Depth (unless entered): the holes are grouped into rows (or columns, whichever needs fewer
   sections), and one section across the side per row shows each hole's profile. A blind hole's
   depth is the shallowest floor of three lines down the hole (a drill point does not count);
   a through hole gets the wall thickness beside it.
4. A sketch on the side (`Hole plugs sketch`) receives the hole outlines (`sketch.replace`), the
   rest of the section is deleted, and the outlines are offset inward by a new design parameter
   `plug_clearance` (`plug_clearance_2`, ... if taken). All round holes are offset in one call;
   other shapes (slots, hexagons) get one call each, toward a point inside them.
5. One `solid.extrude` per plug length, into the material, as new bodies `Plug`, `Plug (2)`, ...
   (`touching: one_body` with **All plugs in one body**).

The whole run is one Undo step. Changing `plug_clearance` in Parameters resizes every plug.

## Limits

- The plug follows the hole's outline at the section depth. Tapered or stepped holes get a
  straight plug of that outline; raise the section depth past a chamfer at the mouth.
- Holes must open into the picked flat side and show as closed outlines in its section.
- Host budget: up to 30 rows of holes for automatic depth and 60 non-round holes per run.
  Enter the depth or pick fewer holes beyond that.
- Plugs are plain bodies; they do not follow the original if it is replaced.

## Build and check

```sh
bash ../../tools/bootstrap.sh
bash scripts/check.sh
bash build.sh          # dist/solidcraft-hole-plugs-<version>.zip
SOLIDCRAFT_CLI=/path/to/solidcraft-cli bash scripts/cli-test.sh
```

`cli-tests/` holds the host cases (`solidcraft-cli plugin test`); their designs are rebuilt from
`scripts/fixtures/` (the mesh fixtures insert the STL the solid fixture exports to `/tmp`).
