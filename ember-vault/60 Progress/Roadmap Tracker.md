---
title: "Roadmap Tracker"
tags: ["ember/progress", "ember/tracker"]
generated: "2026-11-22"
---

# Roadmap tracker

Checklist of every **exit criterion** in [[40-roadmap]], ticked against the `main` branch (last update 2026-11-26, see [[Handover 2026-11-26]]; plan: [[Next Phase Plan — Migration Close & Editor v2]]; next: [[Next Phase Plan — Engine v0.2 & Game 18]]). Tick boxes as work lands. ⚑ = landed with the merge of `titouanthd-docs-crates-games-plan` (2026-11-22).

```mermaid
gantt
  dateFormat YYYY-MM-DD
  title Ember v0.1 — estimated completion per phase
  section Engine core
  P0 Foundations (done)  :done, p0, 2026-11-18, 1d
  P1 Scene core (done)   :done, p1, 2026-11-16, 3d
  P2 Serialization (done):done, p2, 2026-11-18, 7d
  P3 Signals (done)      :done, p3, 2026-11-18, 2d
  P4 Servers (done)      :done, p4, 2026-11-16, 3d
  section Tools
  P5 UI (done)           :done, p5, 2026-11-22, 3d
  P6 Editor (done)       :done, p6, 2026-11-24, 1d
  section Application
  P7 Migration (done)    :done, p7, 2026-11-18, 13d
  P8 Cleanup (done)      :done, p8, after p7, 2d
  section Editor v2
  P9 Editor v2 (done)    :done, p9, after p7, 4d
```

## Phase 0 — Foundations ✅ closed 2026-11-22
- [x] `cargo clippy --workspace --all-targets -- -D warnings` passes *(baseline 2026-11-22)*
- [x] `cargo test --workspace --no-fail-fast` passes *(2,065 / 2,065)*
- [x] New APIs are additive
- [x] `ember_stdlib::juice` has unit tests ⚑
- [x] `MainLoop` headless integration test — `run_headless` + `crates/ember-core/tests/main_loop.rs`
- [x] `Cooldown::running` / `Cooldown::ready(d)` + `#[deprecated]` aliases ⚑
- [x] `primary_action()` *(in `ember-input`)*

## Phase 1 — Scene core ✅ closed 2026-11-26 (headless `hello_scene` tests)
- [x] `NodeTree` + `Sprite`-like node rendered via `ember_render_macroquad` (`crates/ember/examples/hello_scene.rs`; 3 headless tests on `MockRenderer` in the example, run by `cargo test --workspace`)
- [x] process order test — `tests/tree_ordering.rs`
- [x] ready order (bottom-up) test — `tests/ready_ordering.rs`
- [x] stale `NodeId` test — `tests/stale_id.rs`

## Phase 2 — Serialization ✅ closed 2026-11-24 (ADR-037, ADR-038)
- [x] `#[derive(Node)]` struct instantiable via `ClassDB::instantiate`, `#[export]` fields set from `.escene` — `tests/scene_writer.rs`
- [x] `PackedScene` round-trips through `to_ron()` — `tests/packed_scene.rs`
- [x] hand-written `player.escene` instantiates into a `NodeTree`
- [x] `AssetServer` loads PNG → `TextureId` (with renderer, ADR-026)
- [x] UID registry persisted (`uid_registry.ron`)
- [x] `#[export]` → `property_list` / `get_property` / `set_property` on `NodeName` (`f3eedef`, ADR-037)
- [x] `SceneWriter` + `PackedScene::from_tree`: save → load → save round-trips (`d057b2c`)
- [x] font / audio loaders and `AssetServer::reload_changed` hot reload (`a048f66`, ADR-038) — `tests/hot_reload.rs`

## Phase 3 — Signals ✅ closed 2026-11-27 (M4.1 `8b20132`: scene-declared connections)
- [x] Pong paddle→score via signal (`PointScored`)
- [x] deterministic dispatch order — `tests/signal_dispatch_order.rs`
- [x] stale targets skipped — `tests/signal_stale_target.rs`
- [x] cyclic signals don't overflow — `tests/signal_cycle.rs`
- [x] `ScopedConnection` drop disconnects — `tests/scoped_connection.rs`
- [x] scene-declared connections wired from `.escene` *(M4.1 `8b20132`: `register_receiver`, `tests/scene_connections.rs`; Pong's `PointScored` in `pong.escene`)*

## Phase 4 — Servers ✅ closed 2026-11-22 (ADR-033)
- [x] engine crates (except legacy `ember-stdlib`) import no macroquad — games → Phase 7 exit, stdlib → Phase 8 (ADR-033)
- [x] `xtask check-layers` exists *(pass/fail unverified)*
- [x] `MockRenderer` drives a `NodeTree` and records calls
- [x] `LinearPhysics` backend; `ctx.physics()`
- [x] ~~`ember_stdlib::collider` migrated into `LinearPhysics`~~ — dropped: `LinearPhysics` written fresh in `ember-servers` (ADR-028)

## Phase 5 — UI ✅ closed 2026-11-24 (5.1 `cdbc078`, 5.2 `064e44c`, 5.3 `45e44da`, 5.4 `bc8191d`; `make ui-demo` checked by hand)
- [x] `Button`, `FocusManager`, mouse routing, `ButtonClicked` / `FocusChanged` emitted by `UiRoot` (5.3, ADR-036)
- [x] `VBox`, `HBox`, `Stretch`, `Label`, `Panel`, `Image`; bottom-up measuring; built-ins registered (5.2)
- [x] `Control` trait, `ControlBase`, `Anchors`, `Theme::dark()/light()`, `UiRoot` layout (5.1)
- [x] `VBox` with 3 `Button`s, Tab/Enter navigation *(`tests/input.rs` + `make ui-demo`)*
- [x] `ScrollContainer` clips *(`tests/scroll_text.rs` + `make ui-demo`)*
- [x] `TextInput` accepts text *(`tests/scroll_text.rs` + `make ui-demo`)*
- [x] `Theme::dark()`

## Phase 6 — Editor POC ✅ closed 2026-11-24 (6.1 `484ead0` model · 6.2 `e4a725a` window · `129c988` Sync fix; visual check by hand — [[Next Phase Plan — Phase 6 Editor|plan]])
- [x] opens `player.escene`, shows `Player / Sprite / Hitbox` *(tests ✅ `load_edit_save.rs`, `app.rs`, `make editor`)*
- [x] property panel shows `texture`, `size` *(tests ✅)*
- [x] edit `size` → preview updates *(tests ✅)*
- [x] save round-trips *(tests ✅)*

## Phase 7 — Migration
✅ closed 2026-11-27 (17/17 games; ember-wars manual acceptance by the user). *The heading stays bare: the game hubs link to it.*
Per game: `main.rs` ≤ 10 lines · logic unchanged · scenarios green · no `macroquad`.
- [x] snake *(`77d7694`: one root node; `main.rs` 5 lines; no macroquad; 7 `SceneLoop` tests)*
- [x] pong *(`09dd9b8`: `Pong` root + `Scoreboard` via signals; `main.rs` 5 lines; no macroquad; 3 `SceneLoop` tests)*
- [x] simon *(`1d0dc87`: root node + `ember_ui` screens + custom `ColorPad`; `main.rs` 5 lines; no macroquad; 8 `SceneLoop` tests)*
- [x] memory *(`8b08c5d`: root node + `ember_ui` buttons; `main.rs` 5 lines; no macroquad; 8 `SceneLoop` tests)*
- [x] minesweeper *(`237243e`: root node + `ember_ui` buttons; `main.rs` 5 lines; no macroquad; 7 `SceneLoop` tests)*
- [x] freecell *(`9371b95`: root node + `ember_ui` buttons + engine font; `main.rs` 5 lines; no macroquad; 7 `SceneLoop` tests)*
- [x] breakout *(`ee84048`: root node, keyboard only; `main.rs` 5 lines; no macroquad; 6 `SceneLoop` tests)*
- [x] asteroids *(`f03a117`: root node, keyboard only, seeded `Rng`; `main.rs` 5 lines; no macroquad; 7 `SceneLoop` tests)*
- [x] air-hockey *(`66987a2`: root node, engine `Input`, `AudioServer` sounds, engine font; `main.rs` 5 lines; no macroquad; 6 `SceneLoop` tests)*
- [x] bullet-hell *(`8b27a11`: root node, keyboard only; `main.rs` 5 lines; no macroquad; tests untouched; 6 `SceneLoop` tests)*
- [x] pagoda *(`980dc1e`: root node on a virtual resolution; native + web; `main.rs` 5 lines; no macroquad; 105 unit + 6 `SceneLoop` tests)*
- [x] taiji *(`60ba747`: root node on a virtual resolution (ADR-041); `main.rs` 5 lines; no macroquad; 7 scenario + 4 `SceneLoop` tests)*
- [x] zhuo-ji *(`614cf30`: root node; viewport follows the window (ADR-041 amendment, `bebe16d`); `main.rs` 5 lines; no macroquad; 188 unit + 10 scenario + 6 `SceneLoop` tests)*
- [x] bore-inc *(`1b08851`: root node, built in `ready`; engine textures, nearest-filtered (ADR-048); viewport follows the window; `main.rs` 5 lines; no macroquad; 201 unit + 21 scenario + 6 `SceneLoop` tests)*
- [x] jade-garden *(`4ef6142`: root node; viewport follows the window; music on `AudioServer` (ADR-043); native + web; `main.rs` 5 lines; no macroquad; 289 unit + 22 + 1 scenario + 6 `SceneLoop` + 5 music tests)*
- [x] accretion *(`ddf58a6`: root node; high DPI, viewport follows the window; per-frame `frame` snapshot; `main.rs` 5 lines; no macroquad; 125 unit + 2 balance + 6 `SceneLoop` tests; web saves broken before and after, see §5.16)*
- [x] ember-wars — **ported** *(`f16fe0c`: root node; high DPI, viewport follows the window; `main.rs` 5 lines; no macroquad; 302 lib + 20 scenario tests)*
  - [x] node tree *(`0ad070c`: `World` node with catapults, units and projectiles as nodes; signals to the root; draw calls identical to the port; 10 `SceneLoop` tests)* → [[42-acceptance-tests]]
  - [x] manual acceptance *(items 11–15: chapters 1, 2, 5; upgrade UI; save/load — played by the user, 2026-11-27, no problem; spec 42's 20 items all met)*

## Phase 8 — Cleanup ✅ closed 2026-11-27 (M5: `ce5547a` `cbdf5da` `6f3a1fd` `2d013b2`; `make pre-push` passed)
- [x] no `Cooldown::new` / `with_duration` call sites ⚑
- [x] no `juice.rs` in games ⚑
- [x] no macroquad `audio.rs` in games *(reworded in M5.2: the four left — air-hockey, bore-inc, jade-garden, pagoda — are `AudioServer` sound banks; macroquad appears only in their comments)*
- [x] workspace tests + clippy green *(the user's `make pre-push`, 2026-11-27)*
- [x] `CHANGELOG.md` *(`6f3a1fd`; docs-guard allows the root `CHANGELOG.md`)*
- [x] no macroquad-backed `ember-stdlib` module left (`audio`, `config::env_color`, `fonts`, `graphics`, `input`, `juice`, `layout`, `music`, `sprite`, `ui`); allowlist empty *(M5.1 `ce5547a`: `env_color`, `Sprite`, `layout` on engine types, `clock::format_time` new, `music` without `MacroquadMusic`, the rest deleted; `ember-stdlib` has no macroquad dependency)*
- [x] games' local twins (`env_color`, `Sprite`) replaced by engine-typed stdlib versions *(`cbdf5da`: `env_color` ×10, `Sprite` ×2, `format_time` ×3, `centered_rect` ×2; pong's `env_color` and `Sprite` in `2d013b2` after the M4 merge)*

## Phase 9 — Editor v2 (new, see [[Next Phase Plan — Migration Close & Editor v2]])
**Proof — the editor opens Pong (M1):**
- [x] pong described as `games/pong/scenes/pong.escene`; `build_tree` instantiates it *(`f866d2e`: 4 classes, `.env` = overrides only; 6 tests in `tests/scene_file.rs`)*
- [x] editor as a library; a game plugs its `ClassDB` in (ADR-039); `make edit GAME=pong` *(`6aaf9a0`)*
- [x] preview at the scene's real resolution, scaled (camera zoom, ADR-040) *(`dfa8b04`; headless tests; checked in the window 2026-11-27)*
- [x] edit `PlayerPaddle.size` → preview updates → Save → `cargo run -p pong` plays the change *(checked in the window 2026-11-27 on `Ball.size` 20 → 50; no code change)*
- [x] headless `games/pong/tests/editor.rs` *(`6aaf9a0`: 4 tests)*

**Editor v2 (M4):**
- [x] lossless save: connections, ext resources, unknown properties; scene-declared connections wired (closes Phase 3) *(M4.1 `8b20132`: `PackedScene::resave`; `ember-editor/tests/lossless.rs` checks every `.escene` in the repo)*
- [x] add / remove / rename / reparent nodes, undo / redo (ADR-045) *(M4.2 `203c0a4`: `Document` commands, toolbar + shortcuts, close prompt; reparent UI in M4.3a: outline Up / Down / In / Out)*
- [x] typed inspector (bool, number, `Vec2`, `Color`, enum), no 16-property cap *(M4.3a `d373dc4`: toggle / cycle buttons, part fields, colour swatch, `ScrollContainer`; enum via ADR-049 `#[export(enum)]`; preview click-to-select)*
- [x] `app.rs` split into toolbar / outline / inspector / preview panels *(M4.3a `d373dc4`: panel nodes send `NodeSelected` / `PropertyEdited` / `CommandRequested`)*
- [x] a second game opens with `make edit GAME=…` *(G2, 2026-12-02: `make edit GAME=moon-gate` opens [[Moon Gate]]'s levels; headless `games/moon-gate/tests/editor.rs`; round G2 of [[Next Phase Plan — Engine v0.2 & Game 18]])*

## Engine gaps (M2, one ADR each)
- [x] ADR-040 camera offset + zoom *(`dfa8b04`)*
- [x] ADR-041 virtual resolution / letterbox (pagoda, taiji) *(`ef68ce5`)*
- [x] ADR-042 shapes: polygon, regular polygon, arc, ellipse (zhuo-ji, jade-garden, pagoda) *(`20a1c21`; arbitrary polygon deferred)*
- [x] fonts and clips from bytes on wasm (ADR-020 amended) *(`7bdf040`)*
- [x] ADR-046 `ember_stdlib::fx`, engine-typed juice; stdlib may use servers *(`9fa73de`)*
- [x] ADR-043 looping audio / music (bore-inc, jade-garden, pagoda) *(`d5ba842`: `play_looped`, `is_clip_ready`, MP3 natively)*
- [x] ~~ADR-044 runtime window size + resize signal~~ *(covered by the ADR-041 amendment, `bebe16d`: the viewport follows the window; no signal needed)*
- [x] ADR-047 window options: icon, high DPI *(`45392e9`)*

## v0.2 — Engine v0.2 & Game 18
Rounds of [[Next Phase Plan — Engine v0.2 & Game 18]], in plan order.
- [x] V0 close v0.1 *(`v0.1.0` tag on `4356c57`, pushed to `origin`)*
- [x] G1 Game 18 rules: [[Moon Gate]] crate, `rules.rs`, solver, design note *(2026-11-27: 35 tests; every draft level solvable in par)*
- [x] V1.1 frame snapshot, `Cooldown` aliases deleted *(ADR-050, PR #9)*
- [x] V1.2 typed tree queries + node groups *(ADR-051)*
- [x] V1.3 input action map *(ADR-052)*
- [x] V1.4 stdlib text helpers
- [x] V2.1 `TileSet` + `TileMap` *(ADR-053)*
- [x] V2.2 runtime scene change *(ADR-054)*
- [x] G2 Moon Gate on nodes; `make edit GAME=moon-gate` (closes Phase 9) *(2026-12-02: 3 `.escene` levels, pieces as class nodes until V3.3)*
- [x] V3.0 editor spec delta *(2026-12-02: [[v0.2-ember-editor]], Part A as built, Part B contracts for V3.1–V3.3; discrepancy #16 closed)*
- [x] V3.1 editor tile brush *(2026-12-02, ADR-055: palette, Paint / Erase / Pick, a stroke = one `SetProperty` on `rows`, tile sets read beside the scene; 17 tests)*
- [x] V3.2 editor Play / Stop *(2026-12-03, ADR-056: a separate play tree from `to_scene()`, F5 / toolbar / Escape, editing and the panels' keyboard off while playing, muted; Moon Gate 1-01 played to a win in the editor; 17 tests)*
- [x] V3.2b editor UI overhaul *(2026-12-04, ADR-061: menu bar + dropdowns, flat toolbar, docked tabs, status bar, compact Noto Sans theme; `ember-ui` button styles, theme tokens, expanding children, pointer-blocking popups; 22 new tests)*
- [x] V3.3 scene picker + instances *(2026-12-05, ADR-060: Scenes dock tab to open / place, dirty switch prompts, `Document::open_with` + `AssetServer`, resave keeps `instance:` with overrides only, instance contents locked, `AddInstance`, `SceneSet` for embedded pieces; Moon Gate's levels on instances; 19 new tests)*
- [x] V2.3 `AnimatedSprite`, `SpriteFrames`, `Tween` *(ADR-057; Jade Garden's `animation.rs` moved to `ember_stdlib::tween`)*
- [x] V2.4 web platform: `ember_stdlib::storage` + shared `scripts/build-web.sh` *(ADR-058, 2026-12-02: accretion / jade-garden / bore-inc save through it)*
- [x] G3 chapters 1–2 in the editor *(2026-12-05: 17 levels, 8 + 9, made through the editor's `Document` by `examples/import_level.rs`, each won in par with F5; procedural ink-wash art (open question 2), `AnimatedSprite` spirit and flames, `Tween` motions that never block input, synthesized sounds; 26 new tests)*
- [x] V2.5 persistent nodes across a scene change *(ADR-059, 2026-12-05: `make_persistent` from code, `ctx.persistent::<T>(name)`, run before the scene; no `.escene` flag; 9 tests + 1 editor Play test; needed by G4)*
- [x] G4 menu, stars, chapter 3 *(2026-12-05: title and level select built in code, a persistent `Progress` node (ADR-059) saving bests, stars, open levels and mute through `ember_stdlib::storage`; chapter 3 Pond, 8 ink-pool levels, 25 in all; 13 new tests)*
- [ ] V4 ported games on the v0.2 APIs: `frame.rs`, text helpers, typed queries *(added 2026-12-02; can run in parallel)*
- [ ] G5 web + tag `v0.2.0`

## v0.3 — One clean architecture, games made in the editor
Rounds of [[Next Phase Plan — Engine v0.3 Architecture]]; A1 on start after `v0.2.0` is tagged. T runs in parallel with E.
- [x] A0 architecture spec: [[v0.3-01-architecture]], ADR-062 / 063; brief archived *(2026-12-04)*; projects, Lua, node library, [[v0.3-ember-editor]] added *(2026-12-05)*
- [ ] A1 transform hierarchy *(ADR-064)*
- [ ] A2 `ember-stdlib` deleted in one go *(ADR-065)*
- [ ] A3 one collision path *(ADR-066)*
- [ ] A4 games import `ember` only; crate maps refreshed
- [ ] N1 core nodes: `Sprite`, `Shape2D`, `Label2D`, `Camera2D`, `Timer`, audio players *(ADR-069)*
- [ ] N2 physics nodes: areas, bodies, collision shapes *(ADR-070)*
- [ ] N3 `Particles2D`, `Tween`, paths, `ProgressBar`
- [ ] P1 `game.eproject` + `ember-player` *(ADR-067)*
- [ ] S0 Lua spike, native + web — gate *(ADR-068)*
- [ ] S1 script nodes
- [ ] S2 hot reload, errors, API reference
- [ ] E1 start screen + **New Game modal** + templates *(ADR-071)*
- [ ] E2 project dock
- [ ] E3 move / rotate / scale, snap, multi-select
- [ ] E4 groups, script row, Signals tab
- [ ] E5 script tab
- [ ] E6 Project Settings + input map editor
- [ ] E7 Output panel + Export Desktop / Web
- [ ] G1 Game 20 made A to Z in the editor, no Rust
- [ ] T1 Breakout as the reference tree
- [ ] T2 Bullet Hell as a tree + frame-time proof
- [ ] T3 snake, asteroids, air-hockey
- [ ] T4 memory, simon, minesweeper, freecell
- [ ] T5 taiji, pagoda, zhuo-ji
- [ ] T6 accretion, jade-garden, scaling-law
- [ ] R1 every web build re-checked, CHANGELOG, tag `v0.3.0`
