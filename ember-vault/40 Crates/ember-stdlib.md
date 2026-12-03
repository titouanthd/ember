---
title: "ember-stdlib"
tags: ["ember/crate"]
layer: "L1 · Core (legacy utilities)"
path: "crates/ember-stdlib"
loc: 2709
tests: 112
generated: "2026-11-22"
---

# ember-stdlib

**Layer:** L1 · Core (legacy utilities) · **Path:** `crates/ember-stdlib` · **Files:** 20 · **Lines:** 2709 · **`#[test]`:** 112

## Purpose

transform, sprite, collider, config, grid, input, ui widgets, audio, fonts, layout, persistence, graphics/text

## Dependencies (Cargo.toml)

ember-core, glam, macroquad, serde, ron, dotenvy

## Implementation status

🟡 Legacy layer still used by 16/17 games and still depends on macroquad (allow-listed). Shared `juice` (ADR-029) and `music` (`MusicPlayer`) modules merged 2026-11-22. `text`: aligned, shadowed and bold text on a `RenderingServer` (`TextStyle`, `draw`, `measure`, `centered`, `right`, `centered_shadowed`; v0.2 V1.4, [[v0.2-ember-stdlib]]); the games' local copies are not migrated yet. `tween`: `Ease` curves, `Lerp` (`f32`, `Vec2`, `Color`) and `Tween<T>` with delay, yoyo, loop, ping-pong (v0.2 V2.3, ADR-057, [[v0.2-ember-stdlib]]); Jade Garden's `animation.rs` moved onto it.
🟡 Legacy layer still used by 16/17 games and still depends on macroquad (allow-listed). Shared `juice` (ADR-029) and `music` (`MusicPlayer`) modules merged 2026-11-22. `text`: aligned, shadowed and bold text on a `RenderingServer` (`TextStyle`, `draw`, `measure`, `centered`, `right`, `centered_shadowed`; v0.2 V1.4, [[v0.2-ember-stdlib]]); the games' local copies are not migrated yet. `storage`: namespaced key/value saves, RON files on native and `localStorage` on the web through the plugin `web/ember_storage.js` (`Storage`; v0.2 V2.4, ADR-058, [[v0.2-ember-stdlib-storage]]).

## Spec

- No dedicated spec file (covered by [[01-architecture]]).

## See also

- [[Crates MOC]] · [[Roadmap Tracker]] · [[Handover 2026-11-26]]
