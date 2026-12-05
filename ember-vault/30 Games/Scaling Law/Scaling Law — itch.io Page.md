---
title: "Scaling Law — itch.io Page"
tags: ["ember/game", "game/scaling-law", "ember/release"]
game: "Scaling Law"
created: "2026-12-04"
status: "ready to upload"
---

# Scaling Law — itch.io Page

Everything needed to create Scaling Law's itch.io page, prepared with the
[[itch.io Release Guide]]. The third game on `ember-workspace.itch.io`,
after [[Jade Garden]] and [[Pagoda]].

## 1. Files to upload

All build output is git-ignored and can be regenerated from `games/scaling-law/`:

| itch.io field | File | Regenerate |
|---|---|---|
| Uploads | `dist/scaling-law-web.zip` (~650 KB): `index.html` at the root, `scaling-law.wasm`, `mq_js_bundle.js`, `ember_storage.js` | `./tools/build-web.sh`, then `cd dist/web && zip -r -X ../scaling-law-web.zip index.html scaling-law.wasm mq_js_bundle.js ember_storage.js` |
| Cover image | `dist/itch-media/cover-1260x1000.png` (2×; `cover-630x500.png` if refused) | `./tools/itch-media/build-media.sh` |
| Banner (Edit theme → Header) | `dist/itch-media/banner-960x400.png` | same |
| Screenshots | `dist/itch-media/screenshots/01…07-*.png`, 1920×1200 | `node tools/itch-media/capture-screenshots.mjs` |
| Description | `tools/itch-media/description.html` (committed) | open in a browser, copy, paste |

Screenshots, in upload order: `01-title`, `02-garage`, `03-the-lab`,
`04-story-card`, `05-singularity`, `06-final-choice`. **`07-ending` shows the
DAWN ending's text**. It is a spoiler, so leave it out unless you want it.

Sources committed under `games/scaling-law/tools/itch-media/`:

- `cover.svg`: a network that grows column by column in the five era
  accents (cyan → blue → violet → pink → amber) above the planet with an
  amber orbit, the Era V picture. The tagline is "15 MODELS · 5 ERAS · 7 ENDINGS".
- `banner.svg`: the scaling law itself. The 15 generations sit on a straight
  line in log compute, coloured by era, with Prometheus glowing at the top
  and the title on the left.
- `build-media.sh`: copied unchanged from Pagoda / Jade Garden.
- `capture-screenshots.mjs` plus `examples/stage_saves.rs`: staged saves,
  see [[itch.io Release Guide#4. Screenshots]].
- `description.html`: the page copy, formatted for pasting.

## 2. Project settings

| Field | Value |
|---|---|
| Title | **Scaling Law** |
| Project URL | `ember-workspace.itch.io/scaling-law` |
| Short description / tagline | From a perceptron in a garage to a mind that runs the planet. A narrative incremental game about running an AI lab. |
| Classification | Games |
| Kind of project | HTML |
| Release status | Released |
| Pricing | *Your call*: no payments, or donations |
| Uploads | `scaling-law-web.zip`, tick **This file will be played in the browser** |
| Embed options | **Click to launch in fullscreen**. The 1280×800 screen is dense, and fullscreen gives it room. |
| Viewport | leave blank (fullscreen); macroquad letterboxes the 1280×800 design |
| Mobile friendly | ❌ off. Touch works, but the text is too small on a phone. |
| Frame options | ✅ Fullscreen button |
| Genre | **Simulation** (itch.io has no Incremental or Idle genre; Strategy is the alternative) |
| Tags (max 10) | `incremental`, `clicker`, `idle`, `narrative`, `multiple-endings`, `choices-matter`, `management`, `sci-fi`, `minimalist`, `singleplayer` |
| AI generation disclosure | *Your call*. itch.io asks whether the project contains AI-generated content, per kind (code, text, graphics, sound). The game's commits are co-authored by Claude. |
| Made with | Rust, macroquad |
| Average session | About an hour |
| Languages | English |
| Inputs | Mouse, Keyboard |
| Accessibility | Every action has a mouse path; the meters show both a colour and a number |
| Community | Comments |
| Visibility | Draft → Public once the embed is tested |

Page theme (Edit theme), from `src/ui/theme.rs`:

| Slot | Colour |
|---|---|
| Background | `#090A0F` (`BG`, the lab terminal) |
| Inner background | `#11131B` (`PANEL`) |
| Text | `#E6EBF2` (`TEXT`) |
| Links | `#8CD9FF` (Era I cyan) |
| Buttons | `#73A6FF` (Era II blue) |
| Header | banner image, title hidden (the banner already shows it) |
| Font | a monospace if offered (Roboto Mono, Source Code Pro, Inconsolata); the game is set in DejaVu Sans Mono |

## 3. Description

The page copy lives in `games/scaling-law/tools/itch-media/description.html`,
formatted for pasting into itch.io's rich-text editor (Markdown is not
interpreted there). Summary of its sections: hook, premise (the lab, the
15 generations, the safety vs. speed trade-off), Features (eras, story,
three meters, 7 endings, saves), Controls (mouse; Space trains; 1–3
answer cards; M sound; Esc title), Notes (desktop only, local-storage
saves, synthesised sound, fictional companies), Credits.

## 4. Upload checklist

1. [ ] `./tools/build-web.sh` on the commit you're releasing; re-zip.
2. [ ] `./tools/itch-media/build-media.sh` and
       `node tools/itch-media/capture-screenshots.mjs`; check the PNGs by eye.
3. [ ] Create the project with §2's settings, as a **Draft**.
4. [ ] Upload the zip, mark it playable in the browser, set the embed options.
5. [ ] Cover, banner, screenshots 01–06; paste the description; set the theme.
6. [ ] Test the draft in Chrome and Safari: BEGIN, buy, train, answer a
       story card **with the mouse**, Esc → CONTINUE, reload the page and
       check the run is still there.
7. [ ] Publish, then add the URL to [[Scaling Law]] and §8 of [[Browser Build (WASM)]].

## 5. Fixed during release prep

- **Story choices ignored mouse clicks and taps** (only the 1–3 keys
  worked). `App::play` blocks the frame's click so the HUD under a modal
  ignores it, and `event_card` then found the click already used. The card
  now takes back the unused click before drawing its choices
  (`src/app.rs`, test `a_click_picks_a_story_choice`). It was found because
  the screenshot script clicks a choice in the real web build.

## 6. Devlogs

Published: <https://ember-workspace.itch.io/scaling-law>

| # | Date | Title | Copy |
|---|---|---|---|
| 1 | 2026-12-05 ([draft](https://ember-workspace.itch.io/scaling-law/devlog/1833938/devlog-1-510-plays-in-two-days-and-what-you-told-me); cover and Publish by hand) | Devlog #1: 510 plays in two days, and what you told me | `tools/itch-media/devlog-01.html` |

Launch numbers (Analytics tab, 2026-12-05): 753 views (~550 on launch
day, 2026-12-04), 510 browser plays, 4 downloads, 2 ratings, 2
collections, 11k 7-day impressions, 3.52% CTR.

Written with the [[itch.io Devlog Guide]]. Devlog #1's form values (post
type, image attachments, tags, cover) are in the hint box at the top of
`devlog-01.html`; its cover is `tools/itch-media/devlog-01-cover.svg`
(→ `dist/itch-media/devlog-01-cover-1920x1080.png`).

Player feedback to act on (from the page comments):
- Soft lock: spending all money on upgrades before any product leaves no income.
- Research rate in Era V is hard to raise; the sources (staff, Open weights) aren't visible.
- Request: cancel a Grid Contract (with a fee) to lower pollution.
