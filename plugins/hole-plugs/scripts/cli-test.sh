#!/usr/bin/env bash
# Run the plugin's own test cases (cli-tests/*.json) on a real SolidCraft host with
# `solidcraft-cli plugin test`. Needs a build (bash build.sh) and SolidCraft 0.67.0 or later:
#   SOLIDCRAFT_CLI=/path/to/solidcraft-cli bash scripts/cli-test.sh [--out DIR]
# The cases live outside the package folder so the release ZIP never carries them; they are
# copied next to the built plugin in a scratch folder named after the plugin id.
set -euo pipefail
cd "$(dirname "$0")/.."
cli="${SOLIDCRAFT_CLI:-solidcraft-cli}"
id="$(python3 -c 'import json;print(json.load(open("plugin.json"))["id"])')"
stage="${CARGO_TARGET_DIR:-target}/cli-test/$id"
test -f dist/plugin.wasm || { echo "Run build.sh first." >&2; exit 1; }
rm -rf "$stage"
mkdir -p "$stage"
cp plugin.json dist/plugin.wasm "$stage/"
cp -r cli-tests "$stage/tests"
"$cli" plugin test "$stage" --require-cases "$@"
