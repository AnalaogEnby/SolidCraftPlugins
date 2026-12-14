#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../plugins/printable-threads"
: "${SOLIDCRAFT_CLI:=solidcraft-cli}"
command -v "$SOLIDCRAFT_CLI" >/dev/null || { echo 'Set SOLIDCRAFT_CLI to the SolidCraft0.42.0 CLI executable.' >&2; exit 1; }
export SOLIDCRAFT_CLI
python3 tests/host/test_plugin_v03.py "$PWD/dist/solidcraft-printable-threads" "$PWD/dist/solidcraft-printable-threads-0.3.0.zip"
