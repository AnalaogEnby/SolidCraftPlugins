# Hole Plugs for SolidCraft

Makes new bodies that fit the holes of a part, smaller by a radial clearance so they can be
printed and pushed in. Works on imported STL meshes and on solid bodies. User guide:
[GUIDE.md](GUIDE.md).

- Entry: **Hole plugs** (`solidcraft-hole-plugs.plugs-for-holes`), Model tab › Plugins.
- Requires SolidCraft **0.67.0** or later (host tests on 0.67.0 and 0.68.0; 0.1.2 confirmed in the 0.68 GUI). WIT
  `craft:plugin@0.1.0`, capability `commands@0.1`.
- Inputs: `face` (the flat side the holes open into), `holes` (optional picks inside holes),
  `clearance` (mm per side, default 0.2), `depth` (0 = measure), `bottom_gap`, `stick_out`,
  `one_body`, `name`, `inset` (where the plug outline is taken, 0 = automatic).

## How it works

1. A flat face of a solid body gives its plane and outward normal straight from `model.faces`
   (a click can land a little off the exact face). On a mesh, three temporary probe sections
   through the pick give them, as in STL2SKETCH; the normal comes from the two longest flat
   stretches, because between dense holes the stretches are short.
2. `sketch.fit_curves_to_section` cuts the body 0.05 mm below the side. A closed outline is a
   hole when the even-odd parity just inside it differs from the parity at the pick (this also
   works when the part's outer outline does not close in the section). Slivers and outlines too
   small or too narrow for the clearance are left out (`holes_too_small`). Hole picks, if given,
   keep only the holes they land in (inside, or within 0.5 mm of the outline).
3. Depth (unless entered): the holes are grouped into rows (or columns, whichever needs fewer
   sections), and one section across the side per row shows each hole's profile. A blind hole's
   depth is the shallowest floor of three lines down the hole (a drill point does not count);
   a through hole gets the depth of the material beside it (or how far its walls reach when
   the section leaves them open).
4. The plug outlines come from a second section through the middle of the shallowest hole, so
   chamfers, countersinks and rounded edges at the mouths do not make plugs too big. If that
   section misses an outline (SolidCraft's fit can drop the lines of long walls), shallower
   depths down to 0.1 mm are tried. A typed section depth skips this.
5. A sketch on the side (`Hole plugs sketch`) receives the hole outlines (`sketch.replace`), the
   rest of the section is deleted, and the outlines are offset inward by a new design parameter
   `plug_clearance` (`plug_clearance_2`, ... if taken). All round holes are offset in one call;
   other shapes (slots, hexagons) get one call each, toward a point inside them.
6. One `solid.extrude` per plug length, into the material, as new bodies `Plug`, `Plug (2)`, ...
   (`touching: one_body` with **All plugs in one body**).

The whole run is one Undo step. Changing `plug_clearance` in Parameters resizes every plug.

## Limits

- The plug follows the hole's outline at one depth (`outline_depth_mm` in the result). Tapered
  or stepped holes get a straight plug of that outline.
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
