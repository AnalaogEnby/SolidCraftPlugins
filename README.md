# SolidCraftPlugins

Plugins for SolidCraft Desktop. Each plugin has its own section below with a guide and a link
to its releases.

| Plugin | Version | SolidCraft | Releases |
|---|---|---|---|
| [Hole Plugs](#hole-plugs) | 0.1.2 | 0.67.0 or later | [all Hole Plugs releases](https://github.com/AnalaogEnby/SolidCraftPlugins/releases?q=%22Hole+Plugs%22&expanded=true) |
| [STL2SKETCH](#stl2sketch) | 0.1.1 | 0.67.0 or later | [all STL2SKETCH releases](https://github.com/AnalaogEnby/SolidCraftPlugins/releases?q=STL2SKETCH&expanded=true) |
| [Printable Threads](#printable-threads) | 0.4.0 | 0.67.0 or later (0.3.0: 0.42.0 only) | [all Printable Threads releases](https://github.com/AnalaogEnby/SolidCraftPlugins/releases?q=%22Printable+Threads%22&expanded=true) |

Every release carries the plugin name in its title ("Hole Plugs 0.1.2", "STL2SKETCH 0.1.1",
"Printable Threads 0.3.0") and in its tag (`hole-plugs-v<version>`, `stl2sketch-v<version>` or
`printable-threads-v<version>`). The links above search
the release list for the plugin name; GitHub's release search covers titles and notes, not tags.

---

## Hole Plugs

Make new bodies that fit the holes of a part, smaller by a clearance you choose, so they can be
printed and pushed in. Works on imported STL meshes and solid bodies.

Tested in the SolidCraft 0.68 dialog on a real design (inserts for the bays of a server front)
and by host tests on SolidCraft 0.67.0 and 0.68.0. Not yet checked in print.

**Releases:** [all Hole Plugs releases](https://github.com/AnalaogEnby/SolidCraftPlugins/releases?q=%22Hole+Plugs%22&expanded=true)

### Install

1. Download `solidcraft-hole-plugs-0.1.2.zip` from the Hole Plugs 0.1.2 release (link above).
2. In SolidCraft (**0.67.0** or later) open **File › Plugins…** and choose **Install plugin…**.
3. Pick the ZIP and confirm the approval.
4. The **Hole plugs** button appears in the Model tab under **Plugins**.

### Use

1. Click **Hole plugs**.
2. Click the flat side the holes open into, between the holes.
3. Optionally click into the holes that should get a plug (empty: all holes in that side).
4. Set the **Clearance (per side)**, default 0.2 mm. Leave **Depth** at 0 to measure each hole.
5. Press **Create plugs**.

Every hole gets a body `Plug`, `Plug (2)`, ... reaching to the hole's bottom (or through the part).
The clearance is the design parameter `plug_clearance`; change it in **Parameters** and all plugs
follow. One Undo removes everything.

More: [guide](plugins/hole-plugs/GUIDE.md) ·
[technical README](plugins/hole-plugs/README.md) ·
[changelog](plugins/hole-plugs/CHANGELOG.md)

### Build and check

```sh
bash tools/bootstrap.sh
cd plugins/hole-plugs
bash scripts/check.sh
bash build.sh          # dist/solidcraft-hole-plugs-<version>.zip
SOLIDCRAFT_CLI=/absolute/path/solidcraft-cli bash scripts/cli-test.sh
```

---

## STL2SKETCH

Turn a flat side of an imported STL into a sketch lying exactly on that side, so you can build
onto the STL (extrude, cut, keep drawing).

**Releases:** [all STL2SKETCH releases](https://github.com/AnalaogEnby/SolidCraftPlugins/releases?q=STL2SKETCH&expanded=true) ·
[latest: 0.1.1](https://github.com/AnalaogEnby/SolidCraftPlugins/releases/tag/stl2sketch-v0.1.1)

### Install

1. Download `solidcraft-stl2sketch-0.1.1.zip` from the
   [release](https://github.com/AnalaogEnby/SolidCraftPlugins/releases/tag/stl2sketch-v0.1.1).
2. In SolidCraft (**0.67.0** or later) open **File › Plugins…** and choose **Install plugin…**.
3. Pick the ZIP and confirm the approval.
4. The **STL to sketch** button appears in the Model tab under **Plugins**.

### Use

1. Insert an STL (**Insert › Mesh** or import the file).
2. Click **STL to sketch**.
3. Click a flat side of the STL, ideally near its middle.
4. Optionally enter a name for the sketch. Leave **Section depth** at 0.02 mm.
5. Press **Create sketch**.

You get a sketch "STL2SKETCH <body name>" on that side. Its normal points out of the material,
so extruding in the positive direction builds onto the STL. A single Undo reverts everything.

### Good to know

- The outline is the STL's section just below the side, approximated with lines and arcs.
  For perpendicular walls it is exactly the side's outline; chamfers or drafts shift it by
  about the section depth.
- Everything lying in that plane ends up in the sketch, not only the picked side.
- The sketch is free geometry and does not follow the STL if the STL is replaced.
- A click too close to an edge or on a curved area stops with a message and changes nothing.
- For coarse scan meshes a larger section depth (e.g. 0.2 mm) can help.

More: [guide](plugins/stl2sketch/GUIDE.md) ·
[technical README](plugins/stl2sketch/README.md) ·
[changelog](plugins/stl2sketch/CHANGELOG.md)

### Build and check

```sh
bash tools/bootstrap.sh
cd plugins/stl2sketch
bash scripts/check.sh
bash build.sh          # dist/solidcraft-stl2sketch-<version>.zip
```

---

## Printable Threads

Modeled metric internal and external threads with radial print clearance, multi-selection,
Top/Bottom start, automatic side detection and an optional lead-in. Version 0.4.0 needs
SolidCraft **0.67.0 or later**. Version 0.3.0 only runs on SolidCraft 0.42: on 0.67 every run
fails, because SolidCraft's Thread command no longer accepts the `form` input it sends.

**Releases:** [all Printable Threads releases](https://github.com/AnalaogEnby/SolidCraftPlugins/releases?q=%22Printable+Threads%22&expanded=true)

### Install

1. Download `solidcraft-printable-threads-0.4.0.zip` from the Printable Threads 0.4.0 release
   (see the link above). The unmodified 0.3.0 download for SolidCraft 0.42 stays under
   [releases/0.3.0/](releases/0.3.0/solidcraft-printable-threads-0.3.0.zip).
2. In SolidCraft choose **Plugins › Install plugin…** and install the ZIP. Replace an existing
   version and restart SolidCraft once afterwards, so the new dialog is loaded.
3. Menu and ribbon entry: **Printable thread**.

The [previous download page](https://solidcraft-printable-threads-download.mapletoffee4.chatgpt.site/)
remains an additional download source for older versions; Git pushes do not change it.

### Use

1. Open **Printable thread**. Faces selected beforehand are taken over; otherwise click
   cylindrical faces into the **Cylindrical faces** field (up to 32; holes and shafts can be mixed).
   The hint under the field says which picks are internal and which external.
2. The dialog sets itself up from the pick, for any diameter. **Manual** fills nominal diameter
   from the face and a matching pitch (your last pitch for that size; 3 mm for 60 mm; otherwise a
   coarse pitch, e.g. M35×3.5, M67×6) as editable suggestions. **Auto** shows the values Run will
   use in greyed-out fields.
3. Choose the start end (**Top** by default; **External start override** can set another end for
   external threads), optionally the 45° lead-in, then **Create threads**.

All threads of one run form a single Undo step; an error rolls back the whole run. The dialog
remembers start, length, clearances, lead-in and your pitch per diameter (per user, not in the
design).

Tested FDM starting point: **M60×3**, internal **0.35 mm radial**, external 0.
For M60, Auto picks the coarse pitch 5.5 mm; for M60×3 choose Manual/Pitch 3 explicitly.

More: [plugin README](plugins/printable-threads/README.md) ·
[changelog](plugins/printable-threads/CHANGELOG.md) ·
guide and test report for 0.3.0: [GUIDE](plugins/printable-threads/GUIDE.md),
[TEST-REPORT](plugins/printable-threads/TEST-REPORT.md)

### Build and check

```sh
bash tools/bootstrap.sh
cd plugins/printable-threads
bash scripts/check.sh
bash build.sh
```

The ZIP is written to `plugins/printable-threads/dist/`. A new build is not byte-identical to an
earlier download.

### Tests with a real CAD host

`cli-tests/` holds test cases for `solidcraft-cli plugin test` (SolidCraft 0.67.0 or later; the CLI
ships in the `.deb`, `.rpm` and AppImage packages):

```sh
bash build.sh
SOLIDCRAFT_CLI=/absolute/path/solidcraft-cli bash scripts/cli-test.sh
```

They run the built plugin on the real host against small saved designs (made by the scripts in
`scripts/fixtures/`): the M60×3 reference pair with and without lead-in, a part with a female
thread on top and a male one below, Auto sizing and two refusals. The M60×3 case also checks
that the plugin's effective-designation clearance gives exactly the volume of SolidCraft's own
`clearance: 0.35` thread. The older Python harness under `tests/host/` was written for
SolidCraft 0.42 and is kept as history. Historical evidence is under `evidence/`, example designs
under `examples/`.

---

## All plugins

### Requirements

Rust with rustup, Cargo, Python 3, Git and, for WASM packaging, wasm-tools
(`tools/bootstrap.sh` installs it). The build first produces a core WASM and then turns it into a
**WASM component**; a core WASM alone cannot be installed. `WASM_TOOLS` can point to a different
binary.

### Publishing releases

In the Actions tab, start **Release › Run workflow** and pick the plugin. The workflow reads the
version from `plugins/<plugin>/plugin.json`, sets the tag `<plugin>-v<version>` and publishes the
release with the ZIP and a SHA-256 file. Release notes come from
`plugins/<plugin>/release-notes/<version>.md`. The release title is "<name> <version>" from
`plugin.json`, so new releases show up in the filtered links above automatically. A plugin's
release notes should not mention the other plugin's name, or the release appears in both lists.
To fix the notes of an already published release, edit the release-notes file, merge it and run
the workflow with action **update-notes**; it only replaces the notes of that version's release.

### Layout

- `plugins/hole-plugs/`: Hole Plugs, its own Rust crate with manifest, WIT, host tests and docs.
- `plugins/stl2sketch/`: STL2SKETCH, its own Rust crate with manifest, WIT, tests and docs.
- `plugins/printable-threads/`: Printable Threads, Rust source, manifest, WIT, tests and docs.
- `tools/`: setup, original-release preparation and host test launcher.
- `releases/0.3.0/`: unmodified published Printable Threads download plus checksum.
- `.github/workflows/check.yml`: per plugin Rust tests, format, Clippy, archive check,
  WASM component build and ZIP artifact.
- `.github/workflows/release.yml`: per-plugin release with tag `<plugin>-v<version>`.

The Printable Threads sources were recovered from the published 0.3.0 ZIP and its SHA-256 was
verified. License: MIT; WIT and third-party licenses are documented separately per plugin.
Technical rules and known limits are in [AGENTS.md](AGENTS.md).
