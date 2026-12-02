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
| **Engine bricks exercised** | `TileMap` + `TileSet` (board), `#[derive(Node)]` pieces, `.escene` levels opened by the editor, input action map (keys + swipe), `change_scene_with` (next level), virtual resolution, `ember_stdlib::text`. Planned: instanced piece scenes (V3.3), `AnimatedSprite`, `Tween`, the editor's tile brush |
| **Status** | G1 ✅ (2026-11-27): rules, undo, BFS solver, 8 draft levels. G2 ✅ (2026-12-02): plays 3 `.escene` levels on the engine's nodes and opens them in the editor; 54 tests |

Game 18: the first game designed for Ember, not ported to it. Name chosen by the user on 2026-11-27 (月门, the round gateway in a Chinese garden wall), in the line of [[Zhuo Ji]], [[Jade Garden]], [[Pagoda]] and [[Taiji]].

## Documents

- README (in the repo, outside the vault): `games/moon-gate/README.md`.
- [[Moon Gate — Design]]

## Links

- [[Games MOC]] · [[Next Phase Plan — Engine v0.2 & Game 18]] · [[Roadmap Tracker#v0.2 — Engine v0.2 & Game 18|v0.2 tracker]]
