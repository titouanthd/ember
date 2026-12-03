#!/usr/bin/env bash
# Builds games/jade-garden/dist/web/ for itch.io (HTML5) through the shared
# scripts/build-web.sh (ADR-058): index.html, mq_js_bundle.js,
# ember_storage.js, jade-garden.wasm. Extra options are passed through
# (e.g. --no-opt, --out <dir>).
#
# No assets: the fonts, levels and music are built into the wasm
# (include_bytes! / include_str!). Progress goes to
# localStorage["jade-garden:progress"]. itch.io media: tools/itch-media/.
#
# Usage: ./tools/build-web.sh   (or `make web GAME=jade-garden`)

set -euo pipefail

WORKSPACE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
exec "$WORKSPACE_DIR/scripts/build-web.sh" jade-garden "$@"
