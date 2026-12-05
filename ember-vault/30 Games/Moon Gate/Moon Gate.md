---
title: "Moon Gate"
tags: ["ember/game", "ember/hub", "game/moon-gate"]
crate: "moon-gate"
platform: "Native (web planned)"
created: "2026-11-27"
---

# Moon Gate

| | |
|---|---|
| **Crate** | `games/moon-gate`: `cargo run -p moon-gate`, `make edit GAME=moon-gate`, `cargo test -p moon-gate` |
| **Platform** | Native (G2); web + mobile swipe planned for G5 |
| **Engine bricks exercised** | `TileMap` + `TileSet` (board, atlas painted in code), `#[derive(Node)]` pieces placed as `instance:` scenes, `.escene` levels made through the editor (tile brush, Place, Play / Stop), input action map (keys + swipe), `change_scene_with` (next level, menus), persistent nodes (`Progress`), `ember_stdlib::storage` (save), `AnimatedSprite` + `SpriteFrames`, stdlib `Tween`, `AudioServer` with synthesized WAVs, virtual resolution, `ember_stdlib::text` |
| **Status** | G1 ✅ (2026-11-27): rules, undo, BFS solver, 8 draft levels. G2 ✅ (2026-12-02): plays 3 `.escene` levels on the engine's nodes and opens them in the editor. G3 ✅ (2026-12-05): chapters 1–2 complete (17 levels), procedural ink-wash art, animation, sounds. G4 ✅ (2026-12-05): title, level select, stars, saved progress on a persistent node, chapter 3 (25 levels); 98 tests |

Game 18: the first game designed for Ember, not ported to it. Name chosen by the user on 2026-11-27 (月门, the round gateway in a Chinese garden wall), in the line of [[Zhuo Ji]], [[Jade Garden]], [[Pagoda]] and [[Taiji]].

## Documents

- README (in the repo, outside the vault): `games/moon-gate/README.md`.
- [[Moon Gate — Design]]

## Links

- [[Games MOC]] · [[Next Phase Plan — Engine v0.2 & Game 18]] · [[Roadmap Tracker#v0.2 — Engine v0.2 & Game 18|v0.2 tracker]]
