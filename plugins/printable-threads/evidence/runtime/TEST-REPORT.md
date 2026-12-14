# Printable Threads 0.3.0 – native runtime verification

Target: the unchanged official Linux-x86_64 SolidCraft **0.42.0** CLI, from source tag `v0.42.0`, commit `1b1e940cc48e4d1d5d01971a4be20e2e55647066`. Each case runs through the persistent MCP interface in an isolated XDG profile, with fresh documents. No production plugin sources were edited by this test harness.

## Result and tested builds

**14/14 full-flow checks passed** on the first 0.3.0 build, recorded in `results/fullflow-basis-build.json`. A subsequent localized improvement preserves the entered length in Auto sizing mode instead of automatically replacing it with a full-cylinder extent. Against the freshly reinstalled final ZIP, **6/6 targeted checks passed**, recorded in `results/final-tested-build.json`. `results/all-summary.json` contains the combined 20 passing checks.

The initial test script had one extra negative fixture containing only two differently sized external shafts. That is correctly allowed by per-face Auto sizing and was not a plugin defect. The negative matching-group fixture was corrected to include an internal bore plus two incompatible external nominal references; this real mixed group is refused with full rollback. Its passing corrected test is part of the final six checks. The exploratory external-only RPC trace is named accordingly and is not counted as a negative regression.

The ZIP was checked and actually installed using `plugin.install`; all invocation approvals came from fresh `plugin.inspect` results on the exact isolated installed package. The manifest declares exactly one entry: `solidcraft-printable-threads.thread`.

## Start positions and different depths

Both selections below deliberately picked near their lower ends. `length=5` must follow the explicit Start choice rather than those picks.

| Geometry | Mode | Actual world-Z thread spans |
|---|---|---|
| Separate cylinders spanning 0–20 and 0–5 mm | Top | 15–20 and 0–5 mm |
| Same separate cylinders | Bottom | 0–5 and 0–5 mm |
| Same separate cylinders | Picked end | 0–5 and 0–5 mm |
| Two holes in one 20-mm block, depths 20 and 5, both mouths at Z=20 | Top | Both 15–20 mm |
| Same two holes | Bottom | Long hole 0–5; short hole 15–20 mm |
| Reversed native Z axis, cylinder spanning world Z=0–20 | Top | World Z=15–20 mm |
| Horizontal X axis | Top | World X=15–20 mm |
| Reversed horizontal Y axis | Top | World Y=15–20 mm |

These values are calculated from actual returned native `ThreadInfo.axis_point`, `axis`, `start` and `end`, not inferred from a requested-length echo. They confirm the per-cylinder endpoints, axis reversal handling and Z/Y/X reference choice. All successful cases remain closed solids with healthy native timelines.

On the final build, **Auto sizing plus explicit length 5 and Top** produces 15–20 / 0–5 mm for the 20/5-mm pair as well. `length=auto` explicitly produces the complete 20/5-mm spans. Auto sizing continues to propose M60 coarse pitch **5.5 mm**; the user's fine-pitch M60×3 is preserved by explicit pitch 3 in Manual mode.

## Automatic side and mixed matching

- Manual mixed selection on two bodies: actual native side recognition gives interior **M60.7x3** and exterior **M60x3**, with nominal diameter 60 and pitch 3 shared by both.
- Mixed selection on one combined body: internal Start Top, external Start Bottom, both lead-ins enabled. Exactly one closed body remains with two modeled native thread features. Its volume is **119254.19534253111 mm³**.
- Auto mixed selection with a **10.2-mm bore and a 12-mm shaft** uses the selected external nominal blank as the common anchor, producing interior **M12.7x1.75** and exterior **M12x1.75**. The bore is prepared as needed to produce the complete shifted profile.
- On the final build, the same Auto mixed group with explicit length 5 produces actual world-Z spans **15–20 mm on both targets**.
- A true mixed group containing external nominal diameters 12 and 14 mm is refused because it has no single external anchor. Its model, timeline, volume and Undo depth remain unchanged.

Each output's `kind` was compared with the native `ThreadInfo.internal` boolean. Native `timeline.inspect` confirmed `modeled:true` and the stored designation. Temporary side-detection and cosmetic preflight features do not remain in the final timeline.

## Lead-in regression and rollback

A native cylinder ring with a fillet on the lower inner rim and a flat upper entrance now receives its upper internal lead-in successfully. This is the geometry that reproduced the earlier false `ambiguous boundary labels` refusal. The generated body is closed and its native feature definitions are healthy.

The negative counterpart—a blind bottom with a remote coplanar step and a fillet at the opposite end—is still refused. The exact original timeline, volume and Undo depth are preserved.

The final saved combined example was reopened in the native host. `selection.get` resolves both lead-in surfaces as actual analytic cones with **45° half-angle**; results are in `results/final-cone-surfaces.json`. This verifies generated geometry in addition to the plugin's `lead_in` flag.

## Transaction and persistence checks

Every successful edit check:

1. adds exactly **one** Undo step;
2. leaves all resulting bodies closed and the timeline free of feature errors;
3. has the expected number of modeled Thread features, with no cosmetic duplicate or leftover detection probe;
4. clears the selection after success;
5. restores the original measured volume with one Undo, then restores the result with Redo;
6. saves a native `.sc` example without requiring subsequent plugin execution.

This test batch does not repeat the 0.2 parameter-link tests because this localized start/side/unified-entry change does not alter scalar expression resolution or native length/depth expression preservation. Nor does it claim a physical print test for new features.

## Reproduction

```sh
SOLIDCRAFT_CLI=/path/to/solidcraft-cli python3 test_plugin_v03.py /path/to/package /path/to/plugin.zip
SOLIDCRAFT_CLI=/path/to/solidcraft-cli python3 final_checks.py /path/to/package /path/to/plugin.zip
SOLIDCRAFT_CLI=/path/to/solidcraft-cli python3 verify_saved_cones.py /path/to/package /path/to/plugin.zip
```

`harness.py` contains the persistent native MCP client. The scripts write JSON-RPC request/response traces, summaries, exact build receipts and saved native examples to their adjacent `results/` folder.

Final component SHA-256: `60618615430d69fca6994f4e6d87caf2bd5e97ec250b997e67248cc381565b54`.

Final manifest SHA-256: `7bd7432c46e58fdb0e77c712710e60b3cf6f42ee428bb0e39c34d1269c5ace01`.

Documentation/evidence may be added to the installable ZIP after these checks while retaining those exact executable bytes and manifest. A real in-dialog Auto button with field-prefilling is not supported by the target host; this suite verifies honest Auto calculation at Run, not a nonexistent UI callback.
