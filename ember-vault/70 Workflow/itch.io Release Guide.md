---
title: "itch.io Release Guide"
aliases: ["itch.io release", "Release a game on itch.io", "itch.io checklist"]
tags: ["ember/workflow", "ember/release"]
created: "2026-12-04"
---

# itch.io Release Guide

How to take an Ember game from a web build to a public page on
`ember-workspace.itch.io`, start to finish. [[itch.io Release Media]]
goes deeper on making the cover and banner; this note covers the whole
release and the itch.io form. Written while releasing [[Pagoda]] and
[[Scaling Law]]; their page notes ([[Pagoda — itch.io Page]],
[[Scaling Law — itch.io Page]]) are the worked examples to copy.

## 0. What a release produces

| Kind | Where | Committed? |
|---|---|---|
| Web bundle + zip | `games/<game>/dist/web/`, `dist/<game>-web.zip` | no (`/dist/` is git-ignored) |
| Cover, banner sources | `games/<game>/tools/itch-media/cover.svg`, `banner.svg` | yes |
| Cover, banner PNGs | `dist/itch-media/*.png` | no |
| Screenshot script | `tools/itch-media/capture-screenshots.mjs` (+ any helper example) | yes |
| Screenshots | `dist/itch-media/screenshots/*.png` | no |
| Page copy | `tools/itch-media/description.html` | yes |
| Page settings + checklist | vault: `30 Games/<Game>/<Game> — itch.io Page.md` | yes |

The docs guard forbids `.md` files outside the vault, so the page copy is
`.html`. It also has to be HTML for pasting anyway (§5).

## 1. Before anything: play the web build like a player

Serve the fresh bundle (`make web GAME=<game>`, then `make web-serve GAME=<game>`)
and play one full loop **with the mouse only** (and by touch, if the page
will be mobile friendly): start, every kind of button, every modal, back
to the title, reload the page, continue.

> Scaling Law shipped to the release step with story choices that ignored
> clicks; only the 1–3 keys worked. A tap could never answer a card. The
> screenshot script caught it because it clicks like a player. Native
> playtesting with the keyboard had hidden it.

## 2. Web bundle and zip

```sh
cd games/<game>
./tools/build-web.sh                       # → dist/web/
cd dist/web && rm -f ../<game>-web.zip \
  && zip -r -X ../<game>-web.zip index.html <game>.wasm mq_js_bundle.js ember_storage.js
unzip -l ../<game>-web.zip                 # index.html must be at the root
```

- Since V2.4 every bundle has **four files**: `index.html`, `<game>.wasm`,
  `mq_js_bundle.js`, `ember_storage.js`. Add `assets/` only if the game's
  `build-web.sh` copies one (most games build their assets into the wasm).
- `wasm-opt` (`brew install binaryen`) shrinks the wasm if installed. It is
  optional: both releases so far zipped under 1 MB without it.
- Zip the *contents*, never the folder. `-X` drops macOS extra attributes.

## 3. Cover and banner

Follow [[itch.io Release Media]] §2–§4: hand-written SVGs with only a
`viewBox`, rendered by `build-media.sh` (Chrome headless first). Sizes:
cover 630×500 (upload the 1260×1000 @2×), banner 960×400.

- Take every colour from the game's palette (`config.rs`, `theme.rs`) and
  every font from the game: a serif stack for the Chinese-themed games,
  `'DejaVu Sans Mono','Menlo',monospace` for Scaling Law.
- Make the cover and banner **different pictures** (Jade Garden: paper vs.
  night; Scaling Law: network + planet vs. the log-compute chart).
- A one-off Python script can place many repeated elements (nodes, points)
  exactly. Commit only the SVG it writes, not the generator.
- Check the PNGs by eye. Small text over busy art (Scaling Law's tagline
  over the orbit ring) needs a dark backing plate.
- SVG trap: a `linearGradient` stroke on a perfectly horizontal or vertical
  `<line>` draws **nothing** (zero-height bounding box). Use a thin `<rect>`
  filled with the gradient, or a solid stroke.

## 4. Screenshots

Always take them from the **real web build** in headless Chrome over the
DevTools protocol, never with `get_screen_data()` (black on macOS/Metal).
Pick one of two patterns, both committed as `tools/itch-media/capture-screenshots.mjs`:

| Pattern | When | Example |
|---|---|---|
| **Live bot** | Short arcade loops: an in-page bot reads WebGL pixels and presses keys through `wasm_exports.key_down/key_press/key_up` | Pagoda: 30+ perfect run, slice, game over |
| **Staged saves** | Long games (incremental, story): a Rust example lets the game's own headless bot play and writes **real save files** at chosen points; the script puts each into `localStorage`, reloads, presses CONTINUE and takes the shot | Scaling Law: `examples/stage_saves.rs`, 7 shots from the title to an ending |

Tips:

- Render at the design size × 1.5 (`Emulation.setDeviceMetricsOverride`
  with `deviceScaleFactor: 1.5`): sharper text, same layout.
- Keys: miniquad key codes (Space 32, Enter 257, digits 48–57). Clicks:
  `Input.dispatchMouseEvent` (`mouseMoved`, `mousePressed`, `mouseReleased`)
  at CSS pixels, which equal design pixels when the viewport matches the
  design size.
- Wait out typewriter text and tweens before a shot (Space skips Scaling
  Law's card text; a click while it types only finishes the text).
- 5–7 shots: title, early game, a juicy mid-game moment, a story or
  decision moment, late game, game over or ending. Flag spoilers in the
  page note and let the owner choose.

## 5. Page copy

The itch.io description field is a **rich-text editor. Markdown is shown
as raw `**` and `###`.** Write the copy as a small HTML page
(`tools/itch-media/description.html`, see Scaling Law's), open it in a
browser, select, copy, paste into the editor. Use paragraphs, `<h3>`,
`<ul>` and links. **Avoid tables**: they don't survive the paste
reliably, so put controls in a list.

Sections that worked: a bold hook line · premise in 2–3 short
paragraphs · Features · Controls · Notes (platform limits, where saves
live, "best score resets when the tab closes" and so on) · Credits (engine,
fonts with their licences, audio).

Check every number in the copy against the code or content (event
counts, endings, run length from the balance bot) before pasting.

## 6. The itch.io form, field by field

| Field | Rule of thumb |
|---|---|
| Title | Capitalised (`Pagoda`, not the crate name `pagoda`). The URL slug can stay lowercase. |
| Short description | One sentence that sells it; it shows on the profile card. |
| Kind of project | HTML |
| Uploads | the zip, tick **This file will be played in the browser** |
| Embed options | **Click to launch in fullscreen**, viewport blank. The click also unlocks web audio. |
| Mobile friendly | only if §1 passed on a real phone; set the orientation |
| Frame options | ✅ Fullscreen button |
| Genre | A fixed dropdown (Action, Puzzle, Rhythm, Simulation, Strategy, Visual Novel, Other…). **There is no Arcade, Incremental or Idle**, so put those words in the tags. The owner chose *Rhythm* for Pagoda; Scaling Law uses *Simulation*. |
| Tags | max 10, lowercase, the missing genre word first |
| AI generation disclosure | the owner's decision, per content kind; surface it, don't pre-fill it |
| Pricing | the owner's decision |
| Inputs, average session, languages | from the controls and the balance numbers |
| Visibility | **Draft** until the draft page has been played (§8) |

## 7. Page theme

In the project's *Edit theme*, use colours from the game's palette:
background = the game's clear colour, inner background = its panel colour,
text = its text colour, links = its brightest accent, buttons = a second
accent. Header: the banner, with the title hidden because the banner already
shows it. Font: the closest Google font to the game's (a serif for the
Chinese-themed games, a monospace for Scaling Law).

### The profile page (`ember-workspace.itch.io`)

The profile has its own theme (Edit profile, left panel). The banner is
`scripts/itch-profile/profile-banner.svg` (960×240, render 1920×480 with
Chrome headless). Recommended: BG `#0B0712`, text `#F2E8CC`, links
`#FFD140`, font Playfair Display, layout Sidebar once the profile text
exists. The profile text goes in *account profile settings*, also as rich
text: one line per game.

## 8. Test the draft, then publish

1. Open the draft page in Chrome **and** Safari: the launch button, first
   frame, audio after the first click, fullscreen button.
2. Play §1's loop once more *on itch.io*. Saves go to `localStorage` on
   itch's HTML host, keyed `<game>:<key>` by `ember_stdlib::storage`, so
   games never collide. Reload and continue.
3. Mobile-friendly games: a real phone; taps never scroll or zoom.
4. Publish. Record the URL in the game's hub note, its README (if any),
   and §8 of [[Browser Build (WASM)]]; tick the checklist in its page note.

## 9. After each release

Fold anything new you learned into this guide, not only into the game's page note.

## 10. Devlogs after launch

Post a first devlog a day or two after launch, while the page still gets
traffic. Everything else (when, structure, the form field by field, the 16:9
cover, the 5-star and follow call to action) is in [[itch.io Devlog Guide]].
