#!/usr/bin/env bash
# Builds games/bore-inc/dist/web/ for itch.io (HTML5) through the shared
# scripts/build-web.sh (ADR-058): index.html, mq_js_bundle.js,
# ember_storage.js, bore-inc.wasm. Extra options are passed through
# (e.g. --no-opt, --out <dir>).
#
# No assets: the font and sprite sheet are built into the wasm
# (include_bytes!); music tracks, once any exist, must be built in too.
# Progress goes to localStorage["bore-inc:progress"].
#
# Usage: ./tools/build-web.sh   (or `make web GAME=bore-inc`)

set -euo pipefail

WORKSPACE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
exec "$WORKSPACE_DIR/scripts/build-web.sh" bore-inc "$@"
