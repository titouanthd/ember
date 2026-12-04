---
title: "Scaling Law"
tags: ["ember/game", "ember/hub", "game/scaling-law"]
crate: "scaling-law"
platform: "Native + WASM"
created: "2026-12-04"
---

# Scaling Law

| | |
|---|---|
| **Crate** | `games/scaling-law` (`cargo run -p scaling-law`) |
| **Platform** | Native + WASM (`make web GAME=scaling-law`) |
| **Game** | 19, the v0.2 release game (`534e1a7`) |
| **Genre** | Narrative incremental: run a fictional AI lab from a perceptron to a planetary mind |
| **Engine bricks exercised** | 1280 × 800 design space with letterboxing, stdlib tweens (ADR-057), `Storage` saves on native and `localStorage` (ADR-058), synthesised audio, RON story content |

## In one paragraph

The player runs Nullpoint Labs across 15 model generations and 5 eras
(the Garage, the Startup, the Lab, the Frontier, the Singularity), buying
hardware, data, power and staff, shipping products and funding research.
A RON story (`content/story.ron`: 35 events, 46 headlines) reacts to
alignment, public trust and planet health, and the final choice leads to
one of 7 endings. A headless bot (`src/sim/bot.rs`) checks the pacing:
careful runs take about 75 min, reckless ones about 48 min.

## Documents

- [[Scaling Law — itch.io Page]]: store page data, media and copy, ready to upload
- Release workflow: [[itch.io Release Guide]]

## Links

- [[Games MOC]] · [[itch.io Release Media]]
