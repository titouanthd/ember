#!/usr/bin/env bash
# Builds games/accretion/dist/web/ for itch.io (HTML5) through the shared
# scripts/build-web.sh (ADR-058): index.html, mq_js_bundle.js,
# ember_storage.js, accretion.wasm. Extra options are passed through
# (e.g. --no-opt, --out <dir>).
#
# No assets: the font is built into the wasm (include_bytes!). Saves go
# to localStorage["accretion:save"] through ember_stdlib::storage.
#
# Usage: ./tools/build-web.sh   (or `make web GAME=accretion`)

set -euo pipefail

WORKSPACE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
exec "$WORKSPACE_DIR/scripts/build-web.sh" accretion "$@"
