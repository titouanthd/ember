#!/usr/bin/env bash
# Builds games/scaling-law/dist/web/ for itch.io (HTML5) through the
# shared scripts/build-web.sh (ADR-058): index.html, mq_js_bundle.js,
# ember_storage.js, scaling-law.wasm. Extra options are passed through.
#
# No assets: the font is built in (include_bytes!) and every sound is
# synthesised at start-up. Saves go to localStorage["scaling-law:run"]
# and ["scaling-law:meta"].
#
# Usage: ./tools/build-web.sh   (or `make web GAME=scaling-law`)

set -euo pipefail

WORKSPACE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
exec "$WORKSPACE_DIR/scripts/build-web.sh" scaling-law "$@"
