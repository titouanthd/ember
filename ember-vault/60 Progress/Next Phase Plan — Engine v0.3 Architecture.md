---
title: "Next Phase Plan — Engine v0.3 Architecture"
aliases: ["v0.3 plan", "Engine v0.3 plan"]
tags: ["ember/progress", "ember/plan", "ember/v0.3"]
created: "2026-12-04"
updated: "2026-12-05"
phase: "v0.3 (A architecture · N nodes · P/S projects & scripting · E editor · G proof game · T ported games · R release)"
estimate: "≈ 44 sessions"
status: "draft — A0 done; the rest starts after v0.2.0 is tagged"
---

# Engine v0.3 — one clean architecture, and games made in the editor

> [!summary] Goal
> 1. **One clean architecture.** macroquad is the only backend (ADR-062); the node tree is the only runtime model (ADR-063); `ember-stdlib` is gone; positions are hierarchical. → [[v0.3-01-architecture]]
> 2. **A real node library** — `Sprite`, `Camera2D`, `Timer`, `Area2D`, `KinematicBody2D`, … — so a game is built from nodes, not written from scratch (ADR-069).
> 3. **Projects and Lua.** A game is a project folder run by one `ember-player`; behaviour that isn't built in is a Lua script on a node (ADR-067, ADR-068).
> 4. **The editor makes a whole game:** New Game modal, project dock, move tools, signals, script tab, project settings, export. → [[v0.3-ember-editor]]
> 5. **The ported games follow the model:** the single-node games become real trees.
>
> **Proof:** Game 20 is made **from A to Z in the editor** — New Game → scenes, nodes, Lua scripts → Export Web — with zero lines of Rust ([[v0.3-ember-editor#1. The A-to-Z walkthrough (the acceptance test)|the walkthrough]]); `make pre-push` green; tag `v0.3.0`.

Direction: 2026-12-04 — keep macroquad, drop wgpu / kira and the NodeTree + ECS + event-driven mix ([[Refactor Research Recap 2026-12-02|brief]] archived as rejected). 2026-12-05 — node tree only confirmed; editor improvements, a New Game modal, more built-in nodes and Lua scripting added.

## Where we start (2026-12-05)

| Area | State |
|---|---|
| v0.2 | Not closed: V3.3, V2.5, G3, G4, V4, G5 (tag `v0.2.0`) remain — [[Next Phase Plan — Engine v0.2 & Game 18]]. **v0.3 rounds after A0 start once `v0.2.0` is tagged.** V3.3 (instances) and V2.5 (persistent nodes) are prerequisites of E2 and the A-to-Z game. |
| Crates | 12 crates, ~35k lines. Largest: `ember-scene` 8.5k, `ember-editor` 7.7k, `ember-ui` 5.3k, `ember-stdlib` 3.9k. ([[Crates MOC]] is stale — refreshed in A4.) |
| Nodes | Built in: `AnimatedSprite`, `TileMap`, the `ember-ui` controls. Everything else is written per game; the editor's `Sprite` / `Player` are demo classes. |
| Editor | Opens one `.escene` through a game's crate (ADR-039); outline, inspector, add node, tile brush, Play / Stop, menu bar and docks (ADR-061). No project concept, no new-game flow, no move handles, no signal UI, no scripts, no export. |
| Games | 19 Rust crates. Real trees: ember-wars, moon-gate, pong. The other 16 are one node wrapping their pre-engine loop. |
| Web | `scripts/build-web.sh` builds `wasm32-unknown-unknown` with macroquad's JS glue — this rules out C Lua (`mlua`) on the web as is (S0). |

## What v0.3 is — and is not

**In:** the architecture spec; transform hierarchy; `ember-stdlib` deleted; one collision path; facade-only imports; the node library; project folders and `ember-player`; Lua scripts on nodes; the editor workflow in [[v0.3-ember-editor]]; Game 20 made in the editor; the ported games as real trees; all web builds re-checked at the end.

**Out (decided):** wgpu, kira / cpal, any ECS or NodeTree↔ECS bridge, an event bus, an egui editor (ADR-034…036, 061).
**Out (not this version):** 3D, networking, visual scripting, a script debugger, animation timeline, editor plugins, a `Plugin` trait (ADR-014), Windows CI, a full pass on ember-wars / moon-gate / pong (user: "later").

---

## Tracks and rounds

One round per session ([[Token Budget]] §2.1). Each engine round has its ADR, headless tests on mocks, a `CHANGELOG.md` line and a spec delta in [[v0.3 Spec Index]].

### A — Architecture (≈ 7)

| # | Round | Sessions | ADR | Needs |
|---|---|---:|---|---|
| **A0** ✅ | Architecture spec, ADR-062 / 063, the brief archived (2026-12-04); extended with projects, Lua, node library, editor delta (2026-12-05) | 1 | 062, 063, 067–069 (proposed) | — |
| **A1** | Transform hierarchy: `Node2D` with local position / rotation / scale, global derived; `AnimatedSprite`, `TileMap`, UI and the editor adopt it; existing flat scenes load unchanged | 2 | 064 | — |
| **A2** | Delete `ember-stdlib` **in one go**: move each module ([[v0.3-01-architecture#4. Where `ember-stdlib` goes (A2, ADR-065)\|§4]]), switch every game's imports, remove the crate, update `xtask`; no shim | 2 | 065 | A1 |
| **A3** | One collision path (stdlib `Collider` vs `PhysicsServer` / `LinearPhysics`) — the base for N2 | 1 | 066 | A2 |
| **A4** | Games import `ember` only; [[Crates MOC]] and crate notes refreshed; [[01-architecture]] marked superseded | 1 | — | A2 |

### N — Node library (≈ 5)

| # | Round | Sessions | ADR | Needs |
|---|---|---:|---|---|
| **N1** | `Node`, `Sprite`, `Shape2D`, `Label2D`, `Camera2D` (follow, limits, shake), `Timer`, `AudioPlayer`, `MusicPlayer`; traits `CanvasItem` / `Node2D`; the editor's demo classes go | 2 | 069 | A1, A2 |
| **N2** | `CollisionShape2D`, `Area2D`, `StaticBody2D`, `KinematicBody2D` (`move_and_slide`, `is_on_floor`), layers / masks, `body_entered` / `body_exited` | 2 | 070 | A3, N1 |
| **N3** | `Particles2D` (pool), `Tween` node, `Path2D` / `PathFollow2D`, `ProgressBar` | 1 | — | N1 |

### P / S — Projects and scripting (≈ 6.5)

| # | Round | Sessions | ADR | Needs |
|---|---|---:|---|---|
| **P1** | `game.eproject`, project loading in `ember-assets`, `ember-player` (native + web), `ember::run_project`; Moon Gate gets a project file as the first user | 2 | 067 | A4 |
| **S0** | **Spike, gate:** a Lua VM in `ember-script` driving one node, on native **and** the web build; benchmark ≥ 1,000 callbacks / frame. Candidates and criteria in ADR-068. **Ends with a go / no-go for you** if web fails | 1 | 068 | P1 |
| **S1** | Script node: attach in `.escene`, lifecycle callbacks, `self` properties, `export` fields, signals up / calls down, `input` / `tree` / `audio` tables, sandbox, errors that don't crash | 2.5 | 068 | S0, N1 |
| **S2** | Hot reload, Output-panel error reporting, the API reference generated into `v0.3-ember-script.md` | 1 | — | S1 |

### E — Editor (≈ 11)

Contracts in [[v0.3-ember-editor]]. ADR-071 (project workflow) is written in E1 and grows with each round.

| # | Round | Sessions | Needs |
|---|---|---:|---|
| **E1** | **Start screen + New Game modal** + templates (Empty, Top-down, Platformer, Grid puzzle); recent games; editor opens a project folder | 1.5 | P1, N2 (templates use bodies), S1 (templates have scripts) |
| **E2** | Project dock: file tree, new scene / script / folder, rename, delete, import, drag scene or texture into the preview | 1.5 | E1, v0.2 V3.3 |
| **E3** | Move / rotate / scale handles, grid and snap, nudge, multi-select | 1.5 | A1 |
| **E4** | Inspector groups + script row + script exports; Signals tab (connect to a script method) | 1.5 | S1 |
| **E5** | Script tab: multi-line `TextEdit` widget, Lua colouring, find, errors inline; external editor + reload | 2 | S2 |
| **E6** | Project Settings modal: general, window, **input map editor**, audio | 1.5 | P1 |
| **E7** | Output panel, F6 play current scene, **Export Desktop / Web** with the prebuilt player, itch.io zip | 1.5 | P1, S2 |

### G — Proof game (≈ 2)

| # | Round | Sessions | Needs |
|---|---|---:|---|
| **G1** | **Game 20**, made only in the editor following the A-to-Z walkthrough (a small platformer — genre decided 2026-12-05 — *Coin Run* as a working title); `tests/a_to_z.rs` automates what it can; exported to web and played by you. Every editor gap found is fixed or logged in the round | 2 | all E, N, S |

### T — Ported games as real trees (≈ 11, parallel track — kept in v0.3, user's call 2026-12-05)

The recipe, per game, one commit per step: (1) pure rules into `rules.rs` with tests; (2) split the big node along what is on screen, using library nodes where they fit; (3) signals up / calls down instead of shared flags; (4) pools for many small things; (5) the root only wires; (6) static structure into `scenes/main.escene`. Behaviour and tests unchanged; you play the game before each push.

| # | Games | Sessions | Needs |
|---|---|---:|---|
| **T1** | **Breakout** — the small reference tree | 1 | A4, N1 |
| **T2** | **Bullet Hell** — `BulletPool` + frame-time test at peak bullets (the no-ECS proof) | 1.5 | T1 |
| **T3** | snake, asteroids, air-hockey | 2 | T1 |
| **T4** | memory, simon, minesweeper, freecell | 2 | T1 |
| **T5** | taiji, pagoda, zhuo-ji | 2 | T1 |
| **T6** | accretion, jade-garden, scaling-law | 2.5 | T1 |

T3–T6 are independent (different `games/<slug>`) and can run in parallel sessions, alongside the E track. **Not in T:** bore-inc (stays one node), ember-wars / moon-gate / pong (already trees; their pass is later).

### R — Release (≈ 1.5)

| # | Round | Sessions |
|---|---|---:|
| **R1** | **Web builds of every game re-checked once, here** (user's call: at the end); ADR statuses flipped; [[v0.3-01-architecture]] flipped to *as built*; `CHANGELOG.md` 0.3.0; tag `v0.3.0` | 1.5 |

**Total ≈ 44 sessions.**

## Order

```mermaid
flowchart LR
  A1 --> A2 --> A3 --> N2
  A2 --> A4 --> P1 --> S0 --> S1 --> S2
  A1 --> N1 --> N2 --> E1
  N1 --> N3
  P1 --> E1 --> E2
  A1 --> E3
  S1 --> E1
  S1 --> E4
  S2 --> E5
  P1 --> E6
  S2 --> E7
  E2 & E3 & E4 & E5 & E6 & E7 & N3 --> G1 --> R1
  A4 --> T1 --> T2 & T3 & T4 & T5 & T6 --> R1
```

Critical path: A1 → A2 → A4 → P1 → S0 → S1 → E1 → E2 → G1 → R1. **S0 is the main risk** (Lua on the web build); it comes early so a "no" changes the plan before the editor rounds depend on it.

## Definition of done (v0.3.0)

- [[v0.3-01-architecture]] describes the code as built; ADR-062…071 accepted (or superseded with a reason).
- No `ember-stdlib`, no ECS crate, no second backend; `make layers` / `make macroquad` green; the Lua VM used only by `ember-script`.
- Every library node is in the inspector, `.escene`, Lua and the docs, with headless tests.
- Game 20 made only in the editor, with no Rust, exported to web and on itch.io ([[itch.io Release Guide]]).
- The T games depend on `ember` only and follow the canonical layout; Bullet Hell's frame-time test passes.
- Every game's web build re-checked in R1; `make pre-push` green; tag `v0.3.0`.

## Decisions log

| Date | Question | Answer |
|---|---|---|
| 2026-12-04 | Backends | macroquad only — ADR-062 |
| 2026-12-04 / 05 | Runtime model | node tree only — ADR-063 |
| 2026-12-05 | bore-inc | stays one node |
| 2026-12-05 | ember-wars / moon-gate / pong full pass | later (not v0.3) |
| 2026-12-05 | web builds during T rounds | once at the end (R1) |
| 2026-12-05 | `ember-stdlib` removal | deleted in one go, no shim |
| 2026-12-05 | editor-made games | yes: projects, node library, New Game modal; Lua proposed (ADR-068) |
| 2026-12-05 | track T (ported games as trees) | stays in v0.3, in parallel with the E track |
| 2026-12-05 | Game 20's genre | platformer |
| 2026-12-05 | New Game templates | all four from E1: Empty, Top-down, Platformer, Grid puzzle |

## Open questions

1. **Lua on the web.** If S0 finds no Lua VM that runs in Ember's web build: Lua native-only (web export for Rust games only), or a different embeddable language that runs everywhere? *Asked at the end of S0.*
2. ~~**Track T timing.**~~ **Decided 2026-12-05: keep T1–T6 in v0.3**, run in parallel with the E track.
3. ~~**Game 20's genre.**~~ **Decided 2026-12-05: a platformer** (as the walkthrough assumes).
4. ~~**Templates.**~~ **Decided 2026-12-05: all four in E1** (Empty, Top-down, Platformer, Grid puzzle).

Live checklist: [[Roadmap Tracker]] · decisions: [[v0.3-50-design-decisions]] · spec: [[v0.3 Spec Index]] · how we work: [[Token Budget]], [[Commit & Push]].
