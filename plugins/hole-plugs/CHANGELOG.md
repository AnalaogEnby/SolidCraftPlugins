# Changelog

## 0.1.0 – 2026-12-19

- First version: one entry **Hole plugs** (`plugs-for-holes`) for SolidCraft 0.67.0 or later.
- Pick the flat side the holes open into (STL mesh or solid body); every hole in it, or only
  the picked holes, gets a plug body: its outline offset inward by the clearance, extruded to
  the measured depth (blind floor or through), with optional bottom gap and stick-out.
- The clearance is a design parameter (`plug_clearance`), so all plugs can be resized later.
- One body per plug, or all in one body. One Undo step.
