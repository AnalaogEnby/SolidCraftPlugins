# Changelog

## 0.1.1 – 2026-12-17

- Guest time limit lowered to 30 s, SolidCraft's default ceiling: 0.1.0 asked for 60 s and the
  dialog refused to run or preview without raising Preferences › Plugins › Max plugin guest time.

## 0.1.0 – 2026-12-17

- First version: one entry **STL to sketch** (`sketch-from-face`) for SolidCraft 0.67.
- Pick a flat side of a mesh (STL) body: the plugin finds its plane, cuts the body just below
  it (default 0.02 mm) with SolidCraft's *Fit Curves to Mesh Section* and puts the fitted lines
  and arcs into a new sketch lying exactly on the side, normal pointing out of the material.
- A flat face of a solid body gets a native sketch on the face with projected edges.
- Optional sketch name and section depth. One Undo step; temporary probe sketches are deleted.
