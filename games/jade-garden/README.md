# jade-garden

A contemplative match-3 puzzle set in an abandoned imperial garden.
Align the jades, wake the garden, recompose a Tang poem.

Inspired by *Bejeweled* (PopCap, 2001) for its match-3 core and
*Monument Valley* (ustwo, 2014) for its contemplative pacing.

**▶ Play in your browser:** [ember-workspace.itch.io/jade-garden-web](https://ember-workspace.itch.io/jade-garden-web)
— no download, no install. A native macOS build is also available
at [ember-workspace.itch.io/jade-garden](https://ember-workspace.itch.io/jade-garden).

## Running

### Native

```sh
cargo run --release -p jade-garden
```

For a standalone build, the binary must sit next to an `assets/`
folder:

```
jade-garden          ← the executable
assets/
├── levels.ron
├── chapitres.ron
├── DejaVuSansMono.ttf
├── NotoSansSC-JadeGarden.otf
└── sonican-*.mp3
```

In dev (`cargo run`), assets are resolved from the source tree
automatically.

### Web (WASM)

```sh
./tools/build-web.sh
```

Produces `dist/web/`:

```
dist/web/
├── index.html
├── jade-garden.wasm   (fonts, levels and music are built in)
└── mq_js_bundle.js
```

Serve it locally with any static server:

```sh
cd dist/web && python3 -m http.server 8080
# → http://localhost:8080
```

On the web, the first click unlocks audio (browser autoplay policy);
after that, everything behaves normally.

## Controls

| Input | Action |
|---|---|
| Click | Select / swap a jade |
| H | Show a hint (3 per game) |
| Tab / F1 | Open / close the in-game help |
| Enter | Continue / confirm |
| R | Replay (from a won or lost screen) |
| Esc | Back to menu |
| Wheel / ↑↓ | Scroll the menu |
| Ctrl (held) | Reveal debug buttons (dev builds only) |

## The six jades

Each type has a distinct silhouette so it reads at a glance even
without colour:

| Shape | Name | Chinese | Meaning |
|---|---|---|---|
| Round | Bai | 白玉 | Purity, mourning |
| Hexagon | Bi | 碧玉 | Harmony, growth |
| Diamond | Qing | 青玉 | Spirit, immortality |
| Octagon | Hong | 红玉 | Joy, celebration |
| Pentagon | Huang | 黄玉 | Earth, prosperity |
| Square | Mo | 墨玉 | Mystery, ink |

## Objectives

Three objective types appear across the campaign:

- **Score N** — reach N points.
- **Clear N jade** — remove N jades of a given type.
- **Trigger N cascades** — chain N cascade reactions. The first
  match after a swap is free; only the cascades that follow count.

## Story

Twelve levels, four chapters, one Tang poem — 《春晓》
(*Spring Dawn*) by Meng Haoran — revealed one character at a time.
After the final level: an epilogue. Between September and November,
a Halloween teaser plays once, the first time you finish the
campaign in that window.

### Speedrunning

Every level is deterministic — the board is generated from a fixed
seed, so two players see the same jades in the same order. The game
tracks your fastest time to each star tier (1★, 2★, 3★) and the
moment of your peak score, and shows them in the level select menu.
The HUD also has a live timer (top-right) for score runs and time
runs.

## Audio backends

Music plays through the Ember engine's `AudioServer` (ADR-043): each
MP3 track is a clip played on a loop, and a small playlist
(`src/audio.rs`) moves to the next track on a timer — the intro once,
then the other two in a loop.

- **Native:** the tracks are read from `assets/`; the engine's audio
  backend decodes MP3 itself.
- **Web:** the tracks are built into the wasm binary and the browser
  decodes them; a track starts once it is decoded.

The Halloween teaser's two shrieks are native-only and played by an OS
player (`afplay` on macOS, `ffplay` or `mpv` elsewhere); without one
they are silent.

## Save file

### Native

Player progress lives in `progress.ron`, in the platform user-data
directory:

- macOS: `~/Library/Application Support/jade-garden/progress.ron`
- Linux: `$XDG_DATA_HOME/jade-garden/` or
  `~/.local/share/jade-garden/`
- Windows: `%APPDATA%\jade-garden\progress.ron`

Override with `$JADE_GARDEN_PROGRESS` if you need a portable setup.

### Web

Progress is saved to `localStorage["jade-garden:progress"]` (a RON
string) through `ember_stdlib::storage` and the shared
`ember_storage.js` plugin (ADR-058), so it survives a page reload.

## Development

> **Test status (engine migration, 2026-11-26):** 324 tests pass and
> 1 is ignored, including 6 headless scene tests (`tests/scene.rs`) and
> 5 playlist tests (`tests/music.rs`).

```sh
# Unit + integration tests
cargo test -p jade-garden

# Balance report (slow — run in release)
cargo test --release -p jade-garden --test balance -- --nocapture

# Objective feasibility
cargo test --release -p jade-garden --test objectives -- --nocapture

# Seed scanner (ignored by default, can take a while)
cargo test --release -p jade-garden --test objectives -- --ignored --nocapture

# Web bundle
./tools/build-web.sh
```

### Regenerating the CJK font subset

The game ships with a subset of Noto Sans SC containing only the 20
poem characters, the title, the author name and the six jade names.
To regenerate it:

```sh
./subset_font.sh
```

Requires `fonttools` (`pip install fonttools`) and `curl`.

### Regenerating the itch.io media

Cover (630×500) and banner (960×400) live as SVG under
`tools/itch-media/`. Regenerate the PNGs with:

```sh
./tools/itch-media/build-media.sh
```

The script uses a Chromium-based browser in headless mode (Chrome,
Brave, Edge, Chromium, Arc) for exact-size rendering, with
`rsvg-convert` and `cairosvg` as fallbacks.

### Colour overrides

In dev builds, the `.env` file can override the palette via
`COLOR_*` variables (e.g. `COLOR_GOLD_R=0.9`). This is a dev tool
only — the release build always uses the compiled-in defaults.

## Credits

See [Full credits](#full-credits) below for music, fonts, and third-party
attributions.

## License

Same as the surrounding `ember-workspace`. Third-party assets have
their own terms — see [Full credits](#full-credits).

## Full credits

### Music

All tracks by **Sonican**, used under royalty-free terms:

- *Modern Chinese Trip — Asian Music Loop* (intro)
- *Modern Trip — Asian Phonk Loop*
- *Asian Phonk Loop 2 — Modern Trip*

If you redistribute the game, verify that your copy of these files
covers redistribution. Alternatively, remove the `.mp3` files and the
game will run silently.

### Fonts

- **Noto Sans SC** — Google / Adobe, SIL Open Font License 1.1.
  The game ships a local subset (`NotoSansSC-JadeGarden.otf`)
  generated by `subset_font.sh`: only the 20 poem characters, the
  title 《春晓》, the author name 唐孟浩然, the six jade names
  白玉碧玉青玉红玉黄玉墨玉, and basic ASCII.
- **DejaVu Sans Mono** — Bitstream Vera Fonts Copyright,
  Arev Fonts Copyright, public-domain additions by the DejaVu
  project. License is permissive.

### Poem

《春晓》 (*Spring Dawn*) by **Meng Haoran** (唐, 689–740). Public
domain.

春眠不觉晓
处处闻啼鸟
夜来风雨声
花落知多少

### Inspirations

- **Bejeweled** (PopCap, 2001) — match-3 core, cascade scoring.
- **Puzzle & Dragons** (GungHo, 2012) — East Asian aesthetic.
- **Monument Valley** (ustwo, 2014) — contemplative pacing.
- **Journey** (thatgamecompany, 2012) — environmental narration,
  no dialogue.
- **Zachtronics** puzzle games — shape-matched hint ring pattern.

### Engine

Runs on the Ember engine as a node tree (`src/scene.rs`): drawing goes
through the `RenderingServer` and sound through the `AudioServer`, with
macroquad as the backend. See `Cargo.toml` for the full dependency
list.

### Sound effects

The Halloween teaser falls back to macOS built-in system sounds
(`Glass.aiff`, `Sosumi.aiff`) when no override is provided. Drop your
own `assets/scare.wav` or `assets/scream.wav` to replace them.

## Documentation

Design notes, session logs and release notes live in the Obsidian vault: `ember-vault/30 Games/Jade Garden/` (hub note: `Jade Garden.md`).
