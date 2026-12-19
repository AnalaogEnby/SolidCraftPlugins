# Hole Plugs: guide

Hole Plugs makes bodies that fit into the holes of a part, for example covers for the
ventilation holes of a front panel, pins for a peg board, or test plugs for a fit.

## Install

1. Download `solidcraft-hole-plugs-<version>.zip` from the release.
2. In SolidCraft (0.67.0 or later) open **File › Plugins…** and choose **Install plugin…**.
3. Pick the ZIP and confirm the approval.
4. The **Hole plugs** button appears in the Model tab under **Plugins**.

## Use

1. Click **Hole plugs**.
2. **Flat side with the holes:** click the flat side the holes start from, between the holes
   and not right at an edge.
3. **Only these holes** (optional): click into the holes that should get a plug. Leave it
   empty for all holes in that side.
4. **Clearance (per side):** how much smaller than the hole the plug is all around. 0.2 mm is
   an easy push fit for most FDM prints; use 0.1 mm for a tight fit.
5. **Depth:** 0 measures each hole. Enter a value for shorter plugs.
6. Optional: **Gap at the bottom**, **Stick out** (plugs stand above the side, e.g. to pull
   them out again), **All plugs in one body**, a **Feature name**.
7. Press **Create plugs**.

You get a sketch `Hole plugs sketch` with the hole outlines and the plug outlines, an extrude
`Hole plugs` and one body per plug (`Plug`, `Plug (2)`, ...). Holes of different depths get one
extrude each (`Hole plugs 2`, ...). One Undo removes everything.

## Change the clearance later

The clearance is the design parameter `plug_clearance`. Open **Parameters**, change it, and
every plug is rebuilt with the new size.

## Good to know

- Works on STL meshes and solid bodies; the plugs are always solid bodies, ready to export.
- Click the face the holes open into: on an STL that is the mesh itself, on a solid body its
  flat face. Every opening of that face counts as a hole, also big ones such as the bays of a
  frame; use **Only these holes** to choose.
- The plug shape is taken in the middle of the holes, so a chamfer, countersink or rounded edge
  at the mouth does not make plugs too big. **Section depth** sets that depth by hand.
- Outlines too small or too narrow for the clearance are left out.
- Round holes, slots, hexagons and other outlines made of lines and arcs work.
- A click that hits no hole, or a side without holes, stops with a message and changes nothing.
