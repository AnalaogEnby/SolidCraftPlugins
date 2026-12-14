# Auto button and prefilled plugin dialog: SolidCraft 0.42.0

Examined immutable source tag `v0.42.0`, commit `1b1e940cc48e4d1d5d01971a4be20e2e55647066`, and the official Linux CLI 0.42.0.

## Result

A real **Auto** action button inside the existing generated plugin dialog that runs code and writes inferred values back into its open fields is **not available to a standalone plugin in this host version**. Automatic calculations at Run time are supported. The distinction must remain visible to the user.

## Exact blockers

- `crates/craft-plugin/wit/plugin.wit:1–54`: `craft:plugin@0.1.0`, imports only commands/log/control/files/clock, exports `entry.execute`. There is no UI interface, field setter, change notification, callback or custom panel export.
- `crates/craft-plugin/src/lib.rs:49`: the only served capability is `commands@0.1`.
- `crates/craft-plugin/src/lib.rs:300–307`: a declared entry contains only name, effect, input_schema and slots; unknown entry fields are denied. There is no action declaration.
- `crates/ui-egui/src/plugin_menu.rs:84–105`: form kinds are number, integer, boolean, choice and text. There is no action/button kind.
- `crates/ui-egui/src/plugin_menu.rs:158–174`: each property accepts only the corresponding scalar validation keywords and static annotations. Custom action/callback keywords make a schema unsupported.
- `crates/ui-egui/src/plugin_menu.rs:593–610`: opening the entry builds form fields once from the declared static schema. No guest execution occurs on open.
- `crates/ui-egui/src/plugin_menu.rs:636–650`: guest execution is queued only by Run.
- `crates/ui-egui/src/plugin_menu.rs:685–692`: a successful read entry renders returned JSON text; a successful edit entry closes the dialog. Neither result is assigned to any form input.
- `crates/ui-egui/src/plugin_menu.rs:706–710`: only the host-owned Run and Close/Cancel actions are drawn.
- `crates/engine/src/plugin.rs:353–365`: `engine.describe` for a plugin reads the manifest and returns the declared schema unchanged. It does not compute defaults from geometry.
- `crates/engine/src/cmd/inspect.rs:778–790`: ordinary command describe is similarly static.
- `crates/engine/src/cmd/edit.rs:277–294`: UI commands such as `ui.palette` in the engine are stubs for app-owned actions, not a general UI field bridge. Plugin calls execute against the engine scratch session; they cannot invoke the desktop control channel's `ui.*` methods.

## Actual refusal checks

Two otherwise valid package copies were inspected using the official CLI without executing guest code, under an isolated XDG profile:

1. Requesting `ui@0.1` fails: `plugin: needs ui 0.1, which this version of SolidCraft does not have; update SolidCraft or the plugin`.
2. Adding an entry-level `actions` declaration fails manifest parsing: `data did not match any variant of untagged enum EntryDeclaration`.

The complete outputs are in `manifest-refusal-tests.json`. The rejected packages are isolated copies; production plugin files were not modified.

## Smallest honest supported alternative

One unified edit entry can expose an `Auto` dropdown/checkbox or the existing literal `auto` in the dimensional text inputs. The guest then reads the selection and computes the effective diameter, coarse-pitch proposal, length and side-specific clearance when Run is clicked. This supports automatic application without pretending the fields were filled beforehand. A separate read entry can display suggestions as JSON but cannot prefill another dialog.

To provide the requested exact interaction requires a SolidCraft host extension: a named action declaration, a read-only suggestion invocation and validated application of returned field values to the currently open dialog. Merely renaming the Run button or adding a checkbox labelled Auto is not the requested button behavior.

## Single plugin-menu entry

`plugin_menu.rs:459–480` renders every declared entry, regardless of whether it declares a menu slot; no hidden flag exists. To show exactly one menu item, the manifest must declare exactly one entry. That entry can detect internal/external geometry itself, and can process mixed selections in a single transaction. Retaining the old internal/external/suggest entries without slots would still leave multiple menu rows.
