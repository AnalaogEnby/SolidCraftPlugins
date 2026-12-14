# Reproduced reported lead-in refusal

Target is unchanged SolidCraft 0.42.0 official Linux CLI, plugin 0.2.0 final component. No plugin source was changed.

## Native minimal fixture

1. `solid.cylinder`: radius 10, height 20, body `Part`.
2. `solid.cylinder`: radius 4, height 20, operation `cut`, targets `[Part]`.
3. `solid.fillet`: lower inside rim edge point `[4,0,0]`, radius 0.5.
4. Select the still straight interior wall at `[4,0,18]`, close to the *upper*, unfilleted free mouth.
5. Run internal M8x1.25, length 18, clearance 0.15, lead-in enabled.

The original plugin reports exactly:

`plugin: invalid input lead_in: The cylinder boundary labels are ambiguous in this body; no lead-in was cut.`

Timeline, Undo depth and measured volume are unchanged. This is not an actually duplicated-label model. Current face names are all unique:

- `F3:blend(F1:bottom|F2:side)`
- `F1:side`
- `F1:top`
- `F1:bottom`
- `F2:side`

The valid chosen upper mouth is rejected because the far lower end's fillet label embeds a pipe separator.

## Source cause

`printable-threads-v02/src/mouth.rs` naively applies `stem.split('|')` to an edge name. It treats the pipe *inside* `blend(faceA|faceB)` as another incident face separator. The resulting fragments do not exist in `model.faces`, so `unique(fragment)` returns false and emits the misleading ambiguity message.

Upstream `crates/doc/src/naming.rs:416–459` expressly documents that blend faces contain embedded pipes and has a nested face-name grammar (`edge_sides` / `face_name_end`) for exactly this reason. Merely counting actual duplicate labels will not reproduce the error.

A conservative fix can avoid grammar copying: obtain current complete face names first, then for each edge remove only the **entire** selected cylinder name plus one boundary pipe as an exact prefix or suffix. Accept the remaining neighbor only if it exactly equals a complete current face name. That decodes the pair using the current known labels, even when either embeds pipes; reject genuinely ambiguous decompositions. Alternatively, a name-free geometric free-end check removes this dependency entirely.

## Artifacts

`blend_fillet-base.sc`, `blend_fillet-report.json`, `results/blend_fillet-rpc.json`, `repro_blend.py` and `harness.py` reproduce the issue. The report includes selected analytic cylinder, all face labels, all edge names, exact error and rollback comparison. `split-top-base.sc` is a nonfailing control showing normal top-face splits already get unique qualified labels.
