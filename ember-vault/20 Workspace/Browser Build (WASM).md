---
title: "Browser Build (WASM)"
tags: ["ember/workspace"]
former-path: "BROWSER_BUILD.md"
imported: "2026-11-22"
---

# Ember — Browser (WASM) Build Guide

Definitive guide for compiling and publishing any Ember game to the browser
(`wasm32-unknown-unknown`), based on the four working implementations:
`games/jade-garden`, `games/bore-inc`, `games/accretion`, and
`games/pagoda`.

**Target Audience:** the next agent / developer shipping a browser game from
this workspace.

**Constraint:** this workspace targets WASM **without** `wasm-bindgen`. We use
`macroquad` → `miniquad`'s native JS imports (`env.console_log`, etc.).

---

## 1. Prerequisites

```bash
rustup target add wasm32-unknown-unknown
```

`scripts/build-web.sh` (§3) auto-installs the target if it is missing,
but installing it once avoids a spurious first-run build failure.

### Dependency target-gating (mandatory)

Any dependency that cannot compile for `wasm32-unknown-unknown` **must** be
placed under a native-only section of the game's `Cargo.toml`. This is the
pattern all four browser-targeted games use:

```toml
[package]
name = "my-game"
version.workspace = true
edition.workspace = true

[dependencies]
ember-core.workspace = true
ember-stdlib.workspace = true
macroquad.workspace = true
glam.workspace = true
serde.workspace = true
ron.workspace = true

[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
dotenvy.workspace = true
# soloud = "1.1"                                       # native C++ audio
# image = { version = "0.25", default-features = false, features = ["png"] }

[dev-dependencies]
pollster = "0.4"

[lib]
name = "my_game"               # underscores in code, dashes in the package name
path = "src/lib.rs"

[[bin]]
name = "my-game"
path = "src/main.rs"
```

Why this matters: `Cargo.lock` is workspace-wide, so native-only crates like
`soloud`, `dotenvy`, and `image` *will* appear in the lockfile when any other
crate uses them. That is **not** a problem — the `[target.'cfg(not(...))']`
section is what keeps them out of the `wasm32` dependency graph. Verify with:

```bash
cargo tree -p my-game --target wasm32-unknown-unknown | grep -E 'soloud|dotenvy|image'
# → must produce no output
```

`pollster` is `[dev-dependencies]` only (used by `#[test]` async harnesses),
so it never reaches the runtime binary on any target.

### Crucial dependency rule

**NEVER** add `wasm-bindgen`, `web-sys`, or `wasm-bindgen-futures` to a game's
`Cargo.toml`. `miniquad` has its own WASM import namespace; `wasm-bindgen`
generates `__wbindgen_placeholder__`, which miniquad does not define. The
module will fail to load in the browser with a `LinkError`.

---

## 2. Code architecture requirements

### A. Path resolution (`paths.rs`)

Browsers have no filesystem. Assets are fetched relative to `index.html`.

```rust
#[cfg(target_arch = "wasm32")]
pub fn assets_dir() -> PathBuf {
    PathBuf::from("assets")
}

#[cfg(not(target_arch = "wasm32"))]
pub fn assets_dir() -> PathBuf {
    // native filesystem logic, e.g. CARGO_MANIFEST_DIR-relative
}
```

### B. Time tracking

`std::time::Instant::now()` is unavailable on `wasm32-unknown-unknown` and
will panic (`unreachable`). Accumulate an `f32` from `dt` instead
(see `games/jade-garden/src/audio.rs`).

### C. Async asset preloading

On the web, `macroquad::audio::load_sound` and `macroquad::text::load_ttf_font`
perform HTTP fetches. They **must** be `.await`ed before the game loop starts.

```rust
#[macroquad::main(window_conf)]
async fn main() {
    // 1. Preload fonts
    let font = load_ttf_font("assets/font.ttf").await.unwrap();

    // 2. Preload audio
    let sound = load_sound("assets/music.mp3").await.unwrap();

    // 3. Start loop
    loop {
        // ... game logic ...
        next_frame().await;
    }
}
```

### D. Progression / save files — `ember_stdlib::storage`

Since v0.2 V2.4 ([[v0.2-50-design-decisions#ADR-058: Cross-platform storage and a shared web build|ADR-058]],
spec [[v0.2-ember-stdlib-storage]]) saves go through one stdlib type:

```rust
use ember_stdlib::storage::Storage;

let store = Storage::new("my-game");            // web key prefix "my-game:"
let progress: Progress = store.load("progress").unwrap_or_default();
store.save("progress", &progress);              // native: ./progress.ron
```

* **Native:** `<dir>/<key>.ron`, `dir` = working directory
  (`Storage::in_dir(ns, dir)` for a user-data folder or a test dir).
* **Web:** `localStorage["<namespace>:<key>"]`. Prefix per game: several
  Ember games share the itch.io origin.
* The bridge is a miniquad plugin, `crates/ember-stdlib/web/ember_storage.js`
  (no `wasm-bindgen`, §1). Its FFI and the `ember_storage_crate_version`
  export live once in `ember_stdlib::storage`; the export reaches the
  game's wasm on its own, **the game references nothing**. The page loads
  the plugin after `mq_js_bundle.js` (§4); the shared build copies it.
* No size cap: plugin version 2 asks for the value's length first.

Users: accretion (`accretion:save`, same key and RON as its old bridge, so
old browser saves load), jade-garden and bore-inc (`<slug>:progress`; their
native user-data paths are unchanged). Pagoda's web best score is still
in-memory (a `thread_local`); moving it is one `Storage` call.

### E. Procedural audio (pagoda)

`macroquad::audio::load_sound` performs an HTTP fetch on web and must be
preloaded before the loop (§2.C). Pagoda generates its clips offline with
`tools/generate-sounds.py` and ships them as WAV files:

* 44.1 kHz, mono, 16-bit PCM — `quad-snd` resamples anything else and short
  slices audibly detune.
* Every clip is optional at runtime: a missing or malformed WAV disables that
  event instead of panicking.
* The test suite parses the `fmt ` chunk and asserts the format, so a bad
  regeneration fails CI rather than shipping silently.
* Browser autoplay policy still applies: the first user gesture must unlock
  the audio context (§7).

---

## 3. The build script (`scripts/build-web.sh`)

One shared script builds any game (v0.2 V2.4, ADR-058). Each web game keeps
a `tools/build-web.sh` that only calls it, so `make web GAME=<game>` works
unchanged:

```bash
#!/usr/bin/env bash
set -euo pipefail
WORKSPACE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
exec "$WORKSPACE_DIR/scripts/build-web.sh" my-game "$@"
```

```text
scripts/build-web.sh <crate> [--out <dir>] [--assets <dir>]... [--exclude <name>]...
                             [--copy <file>]... [--no-opt]
```

| Step | What it does |
|---|---|
| checks | `games/<crate>/Cargo.toml` and `web/index.html` exist; the shell loads `ember_storage.js` **after** `mq_js_bundle.js` |
| 1 | installs `wasm32-unknown-unknown` if missing |
| 2 | `cargo build --release --target wasm32-unknown-unknown -p <crate>` |
| 3 | fresh `<out>` (default `games/<crate>/dist/web`), copies `<crate>.wasm` (bin name = crate name) |
| 4 | `mq_js_bundle.js` for the exact macroquad version (§3.1) |
| 5 | `index.html`, `ember_storage.js`, each `--copy` file |
| 6 | each `--assets <dir>` merged into `<out>/assets/`, then `--exclude <name>` deleted from it |
| 7 | `wasm-opt -Oz` if installed (`brew install binaryen`), unless `--no-opt` |
| 8 | report (`du`, `ls`) |

Game-specific steps (generating media, building an icon) go in the
game's wrapper, before or after the `exec`/call. Today none of the four
games copies assets: their fonts, levels, sprites and sounds are built in
with `include_bytes!` / `include_str!`.

### 3.1 `mq_js_bundle.js` resolution

The bundle must match the compiled macroquad byte-for-byte. The version
comes from `Cargo.lock` (never hardcoded), and the file from, in order:

1. the cargo registry, `$CARGO_HOME/registry/src/*/macroquad-<ver>/js/mq_js_bundle.js`
   (version-scoped path);
2. a version-keyed cache, `target/web-cache/mq_js_bundle-<ver>.js`;
3. a jsDelivr download of that exact tag, then cached.

**Do not** revert this to a hardcoded version or an unscoped
`find … '*macroquad-*' …`: that silently picks whichever macroquad version
is first in the registry. Every message names the resolved version. The
four per-game copies of this block (Rule of Three met 4×) are gone; fix it
once, in `scripts/build-web.sh`.

### 3.2 Per-game divergence

| Aspect | `jade-garden` | `bore-inc` | `accretion` | `pagoda` |
|---|---|---|---|---|
| Wasm / crate name | `jade-garden` | `bore-inc` | `accretion` | `pagoda` |
| Extra options | — | — | — | — |
| Audio assets | `music.mp3` + SFX, built in | — | — | procedural `sfx/*.wav`, built in |
| Save (web) | `localStorage` `jade-garden:progress` | `localStorage` `bore-inc:progress` | `localStorage` `accretion:save` | in-memory |
| itch.io media | `tools/itch-media/` | — | — | `tools/itch-media/` |

## 4. The HTML shell (`web/index.html`)

Macroquad requires a specific setup to initialize WebGL and map input events.

```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Your Game</title>
    <style>
        html, body { margin: 0; padding: 0; height: 100%; background: #000; overflow: hidden; }
        #glcanvas { display: block; width: 100vw; height: 100vh; outline: none; }
        #error { display: none; padding: 2rem; text-align: center; color: white; font-family: sans-serif; }
    </style>
</head>
<body>
    <canvas id="glcanvas" tabindex="1"></canvas>
    <div id="error">
        <h2>Sorry — this browser cannot run the game.</h2>
        <p>It requires WebGL2. Try a recent version of Chrome, Firefox, or Safari.</p>
    </div>

    <script src="mq_js_bundle.js"></script>
    <script src="ember_storage.js"></script>
    <script>
        if (typeof load !== 'function') {
            document.getElementById('glcanvas').style.display = 'none';
            document.getElementById('error').style.display = 'block';
        } else {
            load("your-game-name.wasm");
        }
    </script>
</body>
</html>
```

The `.wasm` filename in `load(...)` **must** match the name produced by
`scripts/build-web.sh` (`<crate>.wasm`).

### 4.1 Mobile / touch shell (pagoda)

Pagoda adds a mobile-oriented shell on top of the template:

* `viewport-fit=cover, maximum-scale=1.0, user-scalable=no` — prevents iOS
  Safari from zooming when the canvas is tapped.
* `touch-action: none`, `-webkit-touch-callout: none`, `user-select: none` —
  no scrolling, long-press menu, or text selection over the canvas.
* A `touchstart` listener focuses the canvas so the first tap also unlocks
  audio.
* The game is click/tap-only. Browsers synthesize mouse events from touches,
  so the Rust input layer does not need a separate touch API. Coordinates are
  converted from window space to the virtual canvas with
  `render::window_to_virtual`, which returns `None` in the letterbox bars.

### 4.2 The storage plugin (every game)

Every shell loads `ember_storage.js` **after** `mq_js_bundle.js` and
**before** `load(...)`, as in the template above. `scripts/build-web.sh`
refuses a shell that does not. If the plugin comes first,
`miniquad_add_plugin` is undefined and the storage imports are stubbed
with "Missed function" warnings (saves silently do nothing). A game that
never saves only gets a console line saying the plugin is not used.

## 5. Local testing

Do not open `index.html` via `file://` — CORS blocks the WASM and assets.
Serve it:

```bash
cd dist/web
python3 -m http.server 8080
# Open http://localhost:8080
```

Check the browser console: asset fetches should succeed and there should be
no missing-import errors. The first load downloads a few hundred KB; hard
reload (Cmd+Shift+R / Ctrl+Shift+R) after every rebuild.

---

## 6. Publishing to Itch.io

1. **Zip the contents, not the folder.** `index.html` must be at the root
   of the `.zip`.
   ```bash
   cd dist/web
   zip -r ../../my-game-web.zip .    # index.html, my-game.wasm, mq_js_bundle.js, ember_storage.js, assets/
   ```
2. **Upload** to Itch.io.
3. **Kind of Project:** HTML.
4. **Embed options:** "Click to launch in fullscreen" (bypasses browser
   autoplay restrictions for audio, and gives the game the whole screen).
5. **Viewport:** leave dimensions blank — macroquad handles canvas resizing.

---

## 7. Common browser pitfalls

*   **`LinkError` on load / missing imports:** `wasm-bindgen` snuck into the
    dependency tree. Remove it. If the missing import is `ember_storage_get`,
    `ember_storage.js` is absent or loaded before `mq_js_bundle.js` (§4.2).
    A console error "Plugin ember_storage version mismatch" means the page
    has an old copy of the plugin: rebuild with `scripts/build-web.sh`.
*   **Panic on load:** you called `Instant::now()` or `SystemTime::now()`.
    Accumulate `f32` from `dt` (see §2.B).
*   **Assets 404:** `paths.rs` returned a native OS path on `wasm32`. Return
    `PathBuf::from("assets")` (see §2.A).
*   **Audio won't play:** browser autoplay policy. You need a "Click to
    start" screen (`AppScreen::WebStart` in `jade-garden`) that opens the
    audio context on the first user gesture.
*   **Audio detuned / chipmunked:** a WAV is not 44.1 kHz mono 16-bit, or the
    `fmt ` chunk declares a different rate than the samples. Regenerate with
    `tools/generate-sounds.py` and run the header tests (see §2.E).
*   **Clicks outside the canvas trigger gameplay:** the game ignores the
    letterbox. Convert through `render::window_to_virtual` and drop `None`.
*   **iOS zoom / scroll on tap:** missing `touch-action: none` or the
    mobile viewport meta tag (see §4.1).
*   **Version mismatch / stale JS glue:** should not happen — §3.1 keys the
    cache on the exact `Cargo.lock` version and scopes the registry lookup.
    If you see it, someone reverted `scripts/build-web.sh` to a hardcoded
    version or `find '*macroquad-*'`. Fix the script, not the symptom.
*   **Black screen / half-rendered:** `next_frame().await` called twice per
    loop iteration. It must be exactly once.
*   **Wasm too big:** install `binaryen` (`brew install binaryen`); the
    script picks up `wasm-opt -Oz` automatically.

---

## 8. Status of the four reference ports

*   `games/jade-garden` — **shipped** to itch.io. Web progress persists in
    `localStorage` since V2.4. Web SFX are silent, and the Halloween teaser
    needs `SystemTime`.
*   `games/bore-inc` — **abandoned jam project**, kept as a WASM reference.
    It still compiles for wasm and is a member of `cargo test --workspace`,
    so a macroquad / glam bump will break it first. Web progress persists
    since V2.4.
*   `games/accretion` — **playable WASM port**, the first with a
    `localStorage` save; since V2.4 it goes through `ember_stdlib::storage`
    with the same key and format.
*   `games/pagoda` — **playable mobile-first WASM port** with procedural SFX
    (§2.E), a touch shell (§4.1) and a Noto Sans SC subset. The reference
    for mobile and audio. Its web best score is still in-memory.

The bundle resolver and the `localStorage` bridge, both once copied per
game, are shared since V2.4 (`scripts/build-web.sh`, `ember_stdlib::storage`).
