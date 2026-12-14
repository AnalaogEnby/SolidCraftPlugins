# Changelog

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
