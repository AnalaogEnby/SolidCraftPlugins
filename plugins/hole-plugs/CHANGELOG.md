# Changelog

## 0.1.2 – 2026-12-19

First published version (0.1.0 and 0.1.1 were test builds).

- Plug outlines are only taken from sections whose curves meet end to end. Deeper sections of
  some solids give curves that touch without sharing points; SolidCraft could not offset those
  ("could not offset the hole outline around ...").
- Outline curves are handed to the offset in their profile order.

## 0.1.1 – 2026-12-19 (test build, not released)

- Fixes from the first test on a real design: plane of solid faces read from the face (a click
  can lie off it), holes found when the outer outline does not close in the section, plug
  outlines taken in the middle of the holes (rounded or chamfered mouths), slivers and too
  narrow outlines left out, whole outlines offset and the plug region read from the sketch.

## 0.1.0 – 2026-12-19 (test build, not released)

- First version: one entry **Hole plugs** (`plugs-for-holes`) for SolidCraft 0.67.0 or later.
- Pick the flat side the holes open into (STL mesh or solid body); every hole in it, or only
  the picked holes, gets a plug body: its outline offset inward by the clearance, extruded to
  the measured depth (blind floor or through), with optional bottom gap and stick-out.
- The clearance is a design parameter (`plug_clearance`), so all plugs can be resized later.
- One body per plug, or all in one body. One Undo step.
