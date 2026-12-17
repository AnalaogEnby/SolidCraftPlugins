# Changelog

## 0.4.0

- Runs on SolidCraft 0.67.0 and later (`min_host_version`). 0.3.0 failed there on every run: the
  Thread command dropped its `form` input, and the thread catalogue refuses designations with
  float noise such as `M60.00000000000001x3`. Designations are now written cleanly (`M60.7x3`).
- Built against `craft:plugin@0.2.0` (world `command-dialog-plugin`, wit-bindgen 0.57.1) with the
  capabilities `commands@0.2`, `dialog@0.1` and `user-storage@0.1`.
- Faces are picked in the dialog's own **Cylindrical faces** field; a selection made before
  opening the dialog is taken over.
- Any diameter: sizes outside the ISO coarse table keep their measured diameter and take the coarse
  pitch of the next smaller catalogue size (Ø35 → M35x3.5, Ø67 → M67x6) instead of being refused.
- Dialog hook: picking a face sets the dialog up. Manual fills diameter from the face and pitch
  from your last pitch for that size (60 mm: 3 mm, else the coarse pitch) as editable suggestions;
  Auto shows the values Run will use. Hints show which picks are internal and external, and fields
  that do not apply are greyed out. Side detection works with display-mesh picks slightly off
  the exact surface.
- The dialog remembers start, length, lead-in, (from Manual runs) clearances and the pitch per
  diameter, per user.
- Holes and shafts picked together only share one size when they can mate (hole 75–102 % of the
  shaft diameter, one shaft size); other picks are each sized on their own instead of failing.
- Thread features are named by their result again (`Printable internal M60x3 +0.35 radial`): the
  0.67 `timeline.redefine` keeps the name a feature was created with.
- Declared field order, sections, a **Create threads** button, and disabled fields where they do
  not apply (sizing fields in Auto, lead-in depth without lead-in).
- Geometry is unchanged: on SolidCraft 0.67 the M60x3 pair with 0.35 mm internal clearance has
  exactly the volume of SolidCraft's own thread with `clearance: 0.35`.
- New host test cases in `cli-tests/` for `solidcraft-cli plugin test`.

## 0.3.0

- One menu action detects internal/external cylinders automatically, including mixed mating selections.
- Explicit Top/Bottom/Picked-end start, with an optional separate external start. Limited lengths respect each target’s chosen end.
- Separate internal/external clearance fields and common mixed nominal size; automatic mixed nominal uses external blanks as reference.
- Main-dialog Auto mode calculates at Run while preserving the entered length limit. True calculate-and-prefill buttons remain blocked by SolidCraft0.42’s UI API.
- Fixes the false internal lead-in refusal caused by nested fillet/chamfer face names in0.2.0.

## 0.2.0

- Optional 45-degree lead-in: native chamfered start outside, conical countersink inside. Entry end follows the selected face pick; blind floors and ambiguous topology are refused.
- Process 1–32 selected cylindrical faces in a single atomic plugin operation. Duplicate picks are processed once; one Undo reverses the whole call.
- Numeric text fields accept SolidCraft length parameters and expressions. Explicit thread length and lead-in depth remain native parameter expressions; diameter, pitch and clearance are evaluated at Run.
- `auto` nominal blank diameter, ISO coarse-pitch suggestions, complete-cylinder length and calibrated clearance starting preset. A read-only suggestions entry previews the values.
- Internal default radial clearance is 0.35 mm, based on the user's successful M60x3 PLA/horizontal print. Automatic clearance is capped at half profile depth for small pitches; excessive manual clearance is refused.
- Prepare unsuitable internal cylinders to the effective minor radius, enabling smaller threads with meaningful radial clearance.
- Preserve the installable 0.1.0 ZIP and its download URL in the version archive.

## 0.1.0

First installable release for SolidCraft 0.42.0: native modeled internal/external metric threads with numeric diameter, pitch, length and radial clearance. Initial internal clearance 0.25 mm, external zero.
