#!/usr/bin/env bash
# Builds games/pagoda/dist/web/ for itch.io (HTML5) through the shared
# scripts/build-web.sh (ADR-058): index.html, mq_js_bundle.js,
# ember_storage.js, pagoda.wasm. Extra options are passed through
# (e.g. --no-opt, --out <dir>).
#
# No assets: fonts and sounds are built into pagoda.wasm (include_bytes!),
# so the page fetches nothing else. itch.io media: tools/itch-media/.
#
# Usage: ./tools/build-web.sh   (or `make web GAME=pagoda`)

set -euo pipefail

WORKSPACE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
exec "$WORKSPACE_DIR/scripts/build-web.sh" pagoda "$@"
