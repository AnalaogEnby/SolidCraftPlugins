# STL2SKETCH – Guide

STL2SKETCH turns a flat side of an imported STL into a sketch lying exactly on that side. You can
keep modeling from it, for example extrude something onto the STL.

## Install

1. In SolidCraft (**0.67.0** or later) open **File › Plugins…** and choose **Install plugin…**.
2. Pick `solidcraft-stl2sketch-0.1.1.zip` and confirm the approval.
3. The **STL to sketch** button appears in the Model tab under **Plugins**.

## Use

1. Insert an STL (**Insert › Mesh** or import the file).
2. Click **STL to sketch**.
3. Click a flat side of the STL, ideally near its middle.
4. Optionally enter a name for the sketch. Leave **Section depth** at 0.02 mm.
5. Press **Create sketch**.

You get a sketch "STL2SKETCH <body name>" on that side. Its normal points out of the material, so
extruding in the positive direction builds onto the STL. A single Undo reverts everything.

## Good to know

- The outline is the STL's section just below the side, approximated with lines and arcs. For
  perpendicular walls it is exactly the side's outline; chamfers or drafts shift it by about the
  section depth.
- Everything lying in that plane ends up in the sketch, not only the picked side.
- The sketch is plain, free geometry and does not follow the STL if the STL is replaced.
- If you click too close to an edge or on a curved area, the plugin stops with a message and
  changes nothing.
- For coarse scan meshes a slightly larger section depth (e.g. 0.2 mm) can help.
- A flat face of a regular solid body works too: you then get a sketch directly on the face with
  projected edges.
