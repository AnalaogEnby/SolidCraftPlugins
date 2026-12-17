# SolidCraftPlugins

Plugins for SolidCraft Desktop. Each plugin has its own section below with a guide and a link
to its releases.

| Plugin | Version | SolidCraft | Releases |
|---|---|---|---|
| [STL2SKETCH](#stl2sketch) | 0.1.1 | 0.67.0 or later | [all STL2SKETCH releases](https://github.com/AnalaogEnby/SolidCraftPlugins/releases?q=STL2SKETCH&expanded=true) |
| [Printable Threads](#printable-threads) | 0.3.0 | 0.42.0 | [all Printable Threads releases](https://github.com/AnalaogEnby/SolidCraftPlugins/releases?q=%22Printable+Threads%22&expanded=true) |

Every release carries the plugin name in its title ("STL2SKETCH 0.1.1", "Printable Threads 0.3.0")
and in its tag (`stl2sketch-v<version>` or `printable-threads-v<version>`). The links above search
the release list for the plugin name; GitHub's release search covers titles and notes, not tags.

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

Modeled metric internal and external threads for SolidCraft 0.42.0 with radial print clearance,
multi-selection, Top/Bottom start, automatic side detection and an optional lead-in.

**Releases:** [all Printable Threads releases](https://github.com/AnalaogEnby/SolidCraftPlugins/releases?q=%22Printable+Threads%22&expanded=true) ·
[latest: 0.3.0](https://github.com/AnalaogEnby/SolidCraftPlugins/releases/tag/printable-threads-v0.3.0)

### Install

1. Download `solidcraft-printable-threads-0.3.0.zip` from the
   [release](https://github.com/AnalaogEnby/SolidCraftPlugins/releases/tag/printable-threads-v0.3.0).
   The same unmodified file is also in the repository under
   [releases/0.3.0/](releases/0.3.0/solidcraft-printable-threads-0.3.0.zip).
2. In SolidCraft choose **Plugins › Install plugin…** and install the ZIP. Replace an existing
   version and restart SolidCraft once afterwards.
3. Menu entry: **Printable thread**.

The [previous download page](https://solidcraft-printable-threads-download.mapletoffee4.chatgpt.site/)
remains an additional download source; Git pushes do not change it.

### Use

1. Select one or more cylindrical faces (up to 32; internal and external can be mixed).
2. Open **Printable thread**. The side of each face (internal/external) is detected automatically.
3. Set nominal size, pitch, length and clearance; choose the start end explicitly
   (**Top** is the default, **External start override** can set another end for external threads).
4. Optionally enable the 45° lead-in, then **Run**.

All threads of one run form a single Undo step; an error rolls back the whole run.

Tested FDM starting point: **M60×3**, internal **0.35 mm radial**, external 0.
For M60, Auto picks the coarse pitch 5.5 mm; for M60×3 choose Manual/Pitch 3 explicitly.

More: [detailed guide](plugins/printable-threads/GUIDE.md) ·
[test report](plugins/printable-threads/TEST-REPORT.md) ·
[changelog](plugins/printable-threads/CHANGELOG.md)

### Build and check

The original release was built with Rust 1.100.0, wit-bindgen 0.46.0 and wasm-tools 1.263.0;
`Cargo.lock` is committed.

```sh
bash tools/bootstrap.sh
cd plugins/printable-threads
bash scripts/check.sh
bash build.sh
```

The ZIP is written to `plugins/printable-threads/dist/`. A new build is not automatically
byte-identical to the historical download.

### Tests with a real CAD host

Install the official SolidCraft 0.42.0 CLI separately; it is not part of this repository.

```sh
python3 tools/prepare-original.py  # or run build.sh first
SOLIDCRAFT_CLI=/absolute/path/solidcraft-cli bash tools/test-host.sh
```

Runtime logs and isolated app data go to `plugins/printable-threads/test-output/` (ignored);
`THREAD_TEST_OUTPUT` changes the target. The host test checks real native thread features,
starts, internal/external detection, lead-in and rollback; Rust tests alone do not replace this
CAD check. Historical evidence is under `evidence/`, example designs under `examples/`.

---

## Both plugins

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
