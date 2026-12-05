---
title: "Next Phase Plan — Engine v0.2 & Game 18"
aliases: ["v0.2 plan", "Engine v0.2 plan", "Game 18 plan"]
tags: ["ember/progress", "ember/plan", "ember/v0.2"]
created: "2026-11-27"
phase: "v0.2 (V0–V3 engine · G1–G5 game)"
estimate: "≈ 24 sessions"
---

# Engine v0.2 and Game 18 — a grid puzzle built in the editor

> [!summary] Goal
> 1. **Ember v0.2** turns the engine from "games run on it" into "games are
>    *made* with it": tiles, animation, input actions, scene changes, and an
>    editor you can paint levels in and press Play.
> 2. **Game 18** is the first game designed for the engine, not ported to it.
>    A grid puzzle with handcrafted levels, an ink-wash look like
>    [[Pagoda]], native + web (mobile swipe).
> 3. **Proof:** every level of Game 18 is an `.escene` made in the editor
>    (`make edit GAME=<slug>`), and Play in the editor runs it. This also
>    closes Phase 9's last box ("a second game opens with `make edit`").
>
> Direction chosen by the user on 2026-11-27: **grid puzzle** (over an
> action platformer and a tower defense). It keeps the game's code small, so
> the engine and editor carry the weight, and its content grows through the
> editor.

## Where we start (2026-11-27)

| Area | State |
|---|---|
| v0.1 | Phases 0–8 ✅; Phase 9 (Editor v2) has one open box; `CHANGELOG.md` on `main` (`6f3a1fd`, merged in PR #7), `0.1.0 — unreleased`, no git tag yet |
| Engine | node tree, signals, `.escene` + `PackedScene`, servers + mocks, `ember-ui`, editor library with undo and a typed inspector (ADR-001…049) |
| Games | 17 / 17 on the engine, no macroquad outside the backends; only Pong is editable |

Live checklist: [[Roadmap Tracker]] · previous plan: [[Next Phase Plan — Migration Close & Editor v2]] · how we work: [[Token Budget]], [[Commit & Push]].

---

## V0 — Close v0.1 (0.5 session) — 🟡 done except the tag (2026-11-27)

> [!note] As built
> `CHANGELOG.md`: `[0.1.0] — 2026-11-27`; the `Cooldown` aliases moved from *Removed* to a new *Deprecated* list ("removed in 0.2.0"); `[0.2.0] — unreleased` opened above it. Tracker: Phase 9's last box points here. **Left for you:** `make pre-push`, push, then `git tag -a v0.1.0 -m "Ember v0.1.0"` on `main` and `git push origin v0.1.0`. Deleting the aliases is a v0.2 change, done in the first engine round (V1.1).

- **You** tag `v0.1.0` on `main` once `make pre-push` is green (spec [[42-acceptance-tests]] §8), and push the tag. `CHANGELOG.md`: `[0.1.0] — 2026-11-27`.
- Phase 9's last box (a second editable game) **moves to v0.2**: Game 18 is that second game (see G2). The tracker says so.
- Fix the one CHANGELOG mismatch found while planning: it lists `Cooldown::new` / `with_duration` under *Removed*, but they are still in `ember-core` as `#[deprecated]` aliases (`crates/ember-core/src/time/cooldown.rs:94`). Reword to *Deprecated* in 0.1.0; **delete them in 0.2.0**, as [[02-principles]] asks for v0.1 deprecations.
- Open a `## [0.2.0] — unreleased` section in `CHANGELOG.md`; every v0.2 round adds its line.

## What v0.2 is — and is not

**In** (each item has evidence from v0.1 or a need in Game 18):

| # | Feature | Why | Round |
|---|---|---|---|
| 1 | **Frame snapshot**: `NodeContext::time()` (elapsed), pointer in world space, viewport | accretion and ember-wars each wrote one; 6 games keep their own `get_time` counter | V1.1 |
| 2 | **Typed tree queries**: `find_by_class`, `children_of::<T>()`, optional groups | [[Doc–Code Discrepancies]] #14; the "children of class `T`" helper seen in M3 | V1.2 |
| 3 | **Input action map**: named actions from RON (keys, gamepad, swipe), `action_pressed` / `action_axis` | spec [[15-input]], discrepancy #13; Game 18 needs keys + swipe for one "move" | V1.3 |
| 4 | **Text helpers** in `ember-stdlib` on `RenderingServer` (centred, shadowed, bold) | deleted with the macroquad `fonts` / `graphics` in M5.1; many games re-wrote them | V1.4 |
| 5 | **`TileSet` + `TileMap` node**: atlas texture, tile ids on a `Grid<T>`, cell ↔ world, compact rows in `.escene` | Game 18's board; also the base for any later level-based game | V2.1 |
| 6 | **Scene change at runtime**: `ctx.change_scene(path)` / load a `PackedScene` from `AssetServer` and swap the root | level select → level → next level; today each game builds one root | V2.2 |
| 7 | **`AnimatedSprite` + `SpriteFrames`** (sheet, named clips, fps, loop) and **`Tween`** in stdlib (from jade-garden's `animation.rs`) | Game 18's player and tile moves; jade-garden is the first user, Game 18 the second | V2.3 |
| 8 | **Editor: tile brush** — palette panel, paint / erase / pick on the preview, undoable (ADR-045 commands) | levels are painted, not typed | V3.1 |
| 9 | **Editor: Play / Stop** in the preview, restoring the document on Stop | stretch goal deferred since M1.4; testing a level without leaving the editor | V3.2 |
| 10 | **Editor: open any scene of a game + place instances** (`instance:` of a sub-scene, grid snap) | Game 18 has ~30 level files and reusable pieces (stone, lantern) | V3.3 |
| 11 | **Web platform: `ember_stdlib::storage`** (files native, `localStorage` web) **+ shared `scripts/build-web.sh`** | browser saves copied per game (accretion) or lost on reload (jade-garden, bore-inc); four copies of the web build; a new incremental game ships on itch.io | V2.4 |
| 12 | **Editor spec delta** `v0.2-ember-editor.md`: `Document`, commands and undo, panels, tile brush, Play / Stop, instances | the v0.2 spec has no editor file; V3.x needs a contract to build against (added 2026-12-02) | V3.0 |
| 13 | **Persistent nodes across a scene change** (Godot's autoloads): nodes marked persistent survive `change_scene`, reachable by name from any scene | V2.2 left them out; G4's stars, progress and music must outlive each level (added 2026-12-02) | V2.5 |
| 14 | **Ported games on the v0.2 APIs**: drop local `frame.rs` / `time` counters, local text helpers, hand-rolled class lookups | proves V1.1, V1.2 and V1.4 beyond Moon Gate; removes copies left after v0.1 (added 2026-12-02) | V4 |

**Out** (stay v0.3+ candidates, per [[00-overview]] §5.2): ~~wgpu backend, ECS~~ (dropped for good on 2026-12-04: [[v0.3-50-design-decisions|ADR-062 / 063]]), scripting, networking, 3D, scene/code hot reload, profiler UI, Windows CI, visual regression tests. Physics against tiles is out too: the puzzle moves on the grid, no bodies needed.

**Debt to pay in passing** (only where a round touches the file): `unwrap` in engine code (discrepancy #12), `trybuild` failure tests for `ember-macros`, ~~the WASM `fetch-mq-bundle.sh` helper (Rule of Three met 4×, [[Browser Build (WASM)]]) in G5~~ paid in V2.4: the whole web build is shared (`scripts/build-web.sh`).

---

## Game 18 — first design draft

> Name: **Moon Gate** (slug `moon-gate`), chosen 2026-11-27 (open question 1). Hub: [[Moon Gate]]; the design as built: [[Moon Gate — Design]].

### Pitch
A small paper-lantern spirit crosses ink-wash courtyards at night. **Every move slides** the spirit until something stops it. Light every lantern in the courtyard to open the gate. Short handcrafted levels, solved in a few moves, with undo and restart always one key away.

### Core loop
1. Pick a level (chapter map, stars earned so far).
2. Swipe / press a direction: the spirit slides to the next obstacle.
3. Passing next to an unlit lantern lights it; the gate opens when all are lit.
4. Solve in **par** moves for a star; undo / restart freely.
5. Next level; a chapter adds one new piece.

### Pieces (one new per chapter, ≈ 10 levels each)
| Chapter | New piece | Rule |
|---|---|---|
| 1 — Courtyard | wall, lantern, gate | slide until blocked; adjacent lantern lights |
| 2 — Garden | stone | a slide into a stone pushes it one cell if free, and stops you |
| 3 — Pond | ink pool | entering one sends you out of its twin, keeping direction |
| (stretch) 4 — Bridge | paper bridge | can be crossed once, then tears into a hole |

### Engine bricks used
`TileMap` (floor, walls), piece scenes (lantern, stone, pool; instanced from V3.3), `AnimatedSprite` (spirit, flame), `Tween` (slides), action map (keys + swipe), `change_scene` (menu ↔ level), `Persistence<T>` (stars), `AudioServer` + `music`, `fx` (light-up burst), `ember-ui` (menu, level select), virtual resolution (ADR-041) for the web/mobile shell.

### Data
- `scenes/levels/<chapter>-<nn>.escene` — one per level, painted in the editor; par moves as an export on the root.
- `scenes/pieces/*.escene` — reusable pieces: templates in G2 (levels hold plain class nodes), placed as `instance:` from V3.3.
- `assets/` — one atlas for tiles + sprites (procedural ink-wash at first, as Pagoda did; drawn art later).

### Tests
- Pure rules (`rules.rs`): slide, push, pool, lantern, win, undo — unit tests, no engine.
- **Every level is solvable in par**: a test runs a BFS solver over each `.escene` and checks the par. Adding a level that can't be solved fails `make pre-push`.
- `tests/scene.rs`: `SceneLoop` on mocks, menu → level → win → next.
- `tests/editor.rs`: open a level in `ember_editor::Document`, paint, save, reload.

---

## Milestones and rounds

One round per session ([[Token Budget]] §2.1); each engine feature is its own round with its own ADR (next free: **ADR-055**), landed just before the game round that needs it (the M2 pattern).

| # | Round | Kind | Sessions | ADR | Unblocks |
|---|---|---|---:|---|---|
| **V0** 🟡 | Close v0.1 (tag, CHANGELOG) — tag left to you | chore | 0.5 | — | v0.2 |
| **G1** ✅ | Game 18 rules: crate, `rules.rs`, solver, design note | game, pure | 1 | — | all G rounds |
| **V1.1** ✅ | Frame snapshot / `time()`; delete the deprecated `Cooldown` aliases | engine | 1 | 050 | G2 |
| **V1.2** ✅ | Typed tree queries + node groups | engine | 0.5 | 051 | G2 |
| **V1.3** ✅ | Input action map | engine | 1.5 | 052 | G2 |
| **V1.4** ✅ | stdlib text helpers | engine | 0.5 | — | G4 |
| **V2.1** ✅ | `TileSet` + `TileMap` node | engine | 2 | 053 | G2, V3.1 |
| **V2.2** ✅ | Runtime scene change | engine | 1 | 054 | G4 |
| **G2** ✅ | Game 18 on nodes: board as `TileMap`, pieces as plain class nodes (instances from V3.3), 3 hand-written levels; `make edit GAME=<slug>` opens them (**closes Phase 9**) | game | 1.5 | — | V3 |
| **V3.0** ✅ | Editor spec delta `v0.2-ember-editor.md` (as built + V3.1–V3.3 to come) | docs | 0.5 | — | V3.1 |
| **V3.1** ✅ | Editor tile brush | editor | 1.5 | 055 | G3 |
| **V3.2** ✅ | Editor Play / Stop | editor | 1 | 056 | G3 |
| **V3.3** ✅ | Editor: scene picker + instance placement; `Document` opens with an `AssetServer` and keeps `instance:` entries on save (nested nodes not written inline); Moon Gate's levels switch their pieces to `instance:` | editor | 1 | 060 | G3 |
| **V2.3** ✅ | `AnimatedSprite`, `SpriteFrames`, stdlib `Tween` | engine | 1.5 | 057 | G3 |
| **V2.4** ✅ | Web platform: `ember_stdlib::storage` + shared web build (added 2026-12-02, run in parallel with V2.3) | engine + tooling | 1 | 058 | G4, G5, the incremental game |
| **V2.5** ✅ | Persistent nodes across a scene change (planned as V2.4; renumbered when V2.4 went to web storage) | engine | 1 | 059 | G4 |
| **G3** ✅ | Chapters 1–2 made in the editor; art, animation, sounds | game + content | 2 | — | G4 |
| **G4** | Menu, level select, stars, persistence; chapter 3 | game | 1.5 | — | G5 |
| **V4** | Ported games on the v0.2 APIs (frame snapshot, text helpers, typed queries) | games, refactor | 1.5 | — | G5 |
| **G5** | Web build + mobile shell, itch.io page ([[itch.io Release Media]]); tag `v0.2.0` | release | 1 | — | — |
| | **Total** | | **≈ 24** | | |

G1 needs no engine change, so it can run in parallel with V1.x (different files: a new `games/<slug>` vs `crates/`). V4 touches only the 17 ported games, so it can run in parallel with any V3 or G round.

## Rounds added on 2026-12-02 (V3.0, V2.5, V4)

Chosen by the user after G2, to give v0.2 more weight before v0.3 is planned (options 1, 4 and 5 of the post-G2 review; the [[Refactor Research Recap 2026-12-02|research recap]]'s wgpu, Lua and ECS stay v0.3 — since rejected on 2026-12-04, see [[Next Phase Plan — Engine v0.3 Architecture]]).

- **V3.0 — Editor spec delta (0.5 session).** New `10 Engine Spec v0.2/v0.2-ember-editor.md`, listed in [[v0.2 Spec Index]]. Part 1, *as built*: editor as a library and a game's `ClassDB` (ADR-039), preview camera (ADR-040), `Document` and its commands with undo (ADR-045), lossless resave, typed inspector and `#[export(enum)]` (ADR-049), the panel nodes and their messages. Part 2, *to build*: the contracts for V3.1 tile brush, V3.2 Play / Stop and V3.3 scene picker + instances, each round filling in its ADR. Also fixes [[Doc–Code Discrepancies]] #16 (stray `---S`) in passing. No code.
- **V2.5 — Persistent nodes (1 session, ADR-059).** *(Planned as V2.4 / ADR-058; renumbered when V2.4 / ADR-058 shipped web storage.)* A node marked persistent (from code, e.g. `tree.make_persistent(id)`, or `persistent: true` on a root-level `.escene` entry — to be settled by the ADR) lives outside the current scene's subtree and is not finalized by `apply_scene_change`; any scene reaches it by name (`ctx.persistent::<T>("Progress")`). Order: persistent nodes process before the scene, in the order they were added. Tests in `crates/ember-scene/tests/persistent_nodes.rs`: survives a chain of changes, keeps its groups and signal connections, `ready` once, removed explicitly, a failed change leaves it alone. Moon Gate's first user is G4's `Progress` node (stars, save data via `Persistence<T>`, music).
- **V4 — Ported games on the v0.2 APIs (1.5 sessions).** Behaviour unchanged, tests untouched and green. (a) accretion and ember-wars drop `src/frame.rs` for `ctx.time()` / `frame()` / `pointer_world()` (ADR-050), and games with their own `time` / `elapsed` counters use `ctx.time()`; (b) the local `centered` / shadowed text helpers (air-hockey, asteroids, breakout, bullet-hell, freecell, memory, minesweeper, simon, and the `fonts.rs` / `ui` of jade-garden, pagoda, taiji, zhuo-ji) give way to `ember_stdlib::text` wherever the pixels match — a game keeps its own helper where they don't, with a comment why; (c) hand-written downcasts / class walks become `get_as` / `children_of` / `find_by_class` (ADR-051). One commit per game. Closes the "no game migrated yet" notes of V1.1, V1.2 and V1.4.

## G1 — Moon Gate rules (1 session) — ✅ done (2026-11-27)

> [!note] As built
> New crate `games/moon-gate` (lib only, depends on `ember-stdlib` for `Grid`; no binary until G2). `level.rs`: the static board and its ASCII form (`#` `.` `@` `L` `G` `o` `1`–`9` `=` `x`), with parse errors. `rules.rs`: `apply(level, state, dir)` → new `State` + ordered `Event`s (`Step`, `Teleport`, `Push`, `Lit`, `Tore`, `GateOpened`, `Won`) or a `MoveError` (`Blocked`, `Endless`, `Won`); `Game` with undo, restart and `within_par`. `solver.rs`: BFS, shortest solution = par. `levels.rs`: 8 draft levels, two per chapter (1–4, bridge included). Tests: 35 (parser 5, solver 3, `tests/rules.rs` 24 — one scenario per rule —, `tests/levels.rs` 3: every level solvable in exactly its par, each chapter's piece needed, ids in order). Rule choices (lantern lights mid-slide, push leaves the spirit in place, pool loops refused, restart clears undo) are in [[Moon Gate — Design#Decisions made in G1|the design note]]. No engine change. **Left for you:** `make pre-push`, then push.

## V1.1 — Frame snapshot (1 session) — ✅ done (2026-11-27)

> [!note] As built
> `NodeTree::time()` (`f64`, summed from `process` `dt` at the start of the pass) and, on `NodeContext`: `time()`, `frame()`, `viewport()`, `camera()`, `pointer()` (first touch, else the mouse), `pointer_world()` (through the renderer's current camera); `DrawContext::time()`, set by `NodeTree::draw`. `Servers` and the runners are unchanged. Tests: `crates/ember-scene/tests/frame_snapshot.rs` (clock, frame count, physics/draw see the frame's time, bad `dt`, viewport with and without a virtual resolution, world pointer through a camera, touch over mouse). `Cooldown::new` / `with_duration` deleted. Decision: [[v0.2-50-design-decisions#ADR-050: Frame snapshot on `NodeContext`|ADR-050]]; spec delta: [[v0.2-21-ember-scene]] (new folder `10 Engine Spec v0.2/`, index [[v0.2 Spec Index]]). No game migrated yet (accretion / ember-wars `frame.rs`, the `time` counters): done when a round touches them. **Left for you:** `make pre-push`, then push.

## V1.2 — Typed tree queries and groups (0.5 session) — ✅ done (2026-11-28)

> [!note] As built
> `NodeTree`: `get_as::<T>` / `get_as_mut::<T>` (downcast), `find_by_class::<T>(from)` / `find_all_by_class::<T>(from)` (descendants of `from`, not `from`, in `descendants` order) and `children_of::<T>(id)` (direct children, already downcast). A class is the Rust type: no `ClassDB` needed. Groups, as a tree-side index (no derive change): `add_to_group`, `remove_from_group`, `is_in_group`, `nodes_in_group` (join order), `groups_of`, `group_names`; a queued `spawn` may join at once; `remove` / `despawn` / `clear` clean up. `NodeContext` forms: whole-tree `find_by_class` / `find_all_by_class` (root included), `children_of` of the current node, group calls on the current node. `.escene`: optional `groups: [...]` per node entry, `format` still 1, written by `from_tree` / `resave` / `SceneWriter` (`NodeRecord.groups`). Tests: `crates/ember-scene/tests/tree_queries.rs`, `node_groups.rs` (order, cleanup on despawn, spawned nodes, file round trip and lossless resave, files without groups, bad names, `instance:` entries). Decision: [[v0.2-50-design-decisions#ADR-051: Typed tree queries and node groups|ADR-051]]; spec deltas: [[v0.2-21-ember-scene]] §2, [[v0.2-30-escene-format]]. Closes [[Doc–Code Discrepancies]] #14. No game migrated to `get_as` yet. **Left for you:** `make pre-push`, then push.

## V1.3 — Input action map (1.5 sessions) — ✅ done (2026-11-28)

> [!note] As built
> `ember-input`: `ActionMap` (serde/RON: `actions: [(name, keys, gamepad, mouse, swipe)]`, optional `swipe_distance` = 32 and `mouse_swipe`; `from_ron` / `to_ron` / `validate`, builder) and `ActionResolver`, which keeps state across frames and fills a new `Input::actions` field. Queries on `Input`: `action`, `action_pressed`, `action_released` (edges across frames, so a second binding does not press again), `action_axis(neg, pos)`, `action_vector(l, r, u, d)`, `swipe()`. Swipes: once per stroke, at `swipe_distance` from the touch-down point (or on lift), dominant direction. `SceneLoop::with_action_map` / `set_action_map` / `action_map` resolve after the virtual-resolution mapping (canvas units). `Key` / `GamepadButton` / `MouseButton` are serde types now. Not done: gamepad sticks and dead zones (no axes exist), asset hot reload (layering), chords. Tests: `crates/ember-input/tests/actions.rs`, `crates/ember-scene/tests/action_map.rs`. Decision: [[v0.2-50-design-decisions#ADR-052: Input action map|ADR-052]]; delta: [[v0.2-15-input]]. Closes [[Doc–Code Discrepancies]] #13. Ran in the V1.2 session at your request (stacked on V1.2's branch). **Left for you:** `make pre-push`, then push.

## V1.4 — stdlib text helpers (0.5 session) — ✅ done (2026-11-28)

> [!note] As built
> New module `ember_stdlib::text`: `TextStyle` (size, colour, optional `FontId`, `Align` left / centre / right, optional `Shadow`, fake `bold` offset, `BOLD_OFFSET` = 0.6 as ember-wars), `draw` (anchor x + baseline y; shadow first, bold = a second pass), `measure` (bold adds its offset), `left_edge`, and the shorthands `centered`, `right`, `centered_shadowed`. Same pixels as the games' own helpers for non-bold text. Tests: `crates/ember-stdlib/tests/text.rs` on `MockRenderer`. No ADR (library module); spec note: [[v0.2-ember-stdlib]]. No game migrated (≈ 9 games keep a local `centered`); each drops it when a round touches it. Stacked on V1.3's branch. **Left for you:** `make pre-push`, then push.

## V2.1 — `TileSet` + `TileMap` node (2 sessions) — ✅ done (2026-11-28)

> [!note] As built
> New module `ember_scene::tiles`. A tile's id is **one character** (its symbol, the level legend: `#`, `.`), `' '` is empty. `TileSet`: optional atlas `texture` path, `tile_size` / `spacing` / `margin`, `tiles` (`symbol`, `name`, optional atlas `(col, row)`, `color` = tint or fill); `.etileset` RON file, an `Asset` (data only), `load_texture` for the atlas; symbols checked printable and unique. `TileMap`, the first built-in scene node (class `"TileMap"`): `position`, `cell_size`, `tile_set` path, `rows` (one string per row in `.escene`, lossless resave), `visible`, `z`; `cell` / `set_cell` / `fill` / `resize` / `rows` / `set_rows` / `used_cells` / `tile_at`; `cell_to_world`, `cell_center`, `cell_rect`, `world_to_cell`, `bounds`. Draws atlas sprites, or colour rects without a texture (procedural art). **Changed from the plan:** cells are `char`s in the map's own row-major storage, not ids on a `Grid<T>` (`Grid` is in `ember-stdlib`, below which `ember-scene` cannot reach; char ids keep the file readable). The game resolves the set after instantiating (nodes have no `AssetServer`). Not done: layers, autotiling, tile collision. Tests: `crates/ember-scene/tests/tilemap.rs` (15). Decision: [[v0.2-50-design-decisions#ADR-053: `TileSet` and the `TileMap` node|ADR-053]]; deltas: [[v0.2-21-ember-scene]] §3, [[v0.2-30-escene-format]] §2. Stacked on V1.4's branch. **Left for you:** `make pre-push`, then push.

## V2.2 — Runtime scene change (1 session) — ✅ done (2026-11-28)

> [!note] As built
> New module `ember_scene::scene_change`. `ctx.change_scene(change)` / `NodeTree::change_scene` store one pending `SceneChange` (last request in a frame wins): `Packed(Arc<PackedScene>)`, `Path(String)` or `Build(closure)` (`ctx.change_scene_with(|tree, lib| …)`, returns the new root floating; `From` a `PackedScene`, `Arc`, `&str`, `String`). The `ClassDB` / `AssetServer` come from the loop: `SceneLoop::with_class_db` / `with_assets`, lent as a `SceneLibrary` (`instantiate`, `instantiate_path`) while the change is applied; nodes still have no `AssetServer`. Applied by `NodeTree::apply_scene_change` at the end of `SceneLoop::process` (and `init`), after the pass's last flush: build the new root in the same tree (ids stay unique), finalize the old nodes (old root's subtree bottom-up, then other old nodes), `set_root`, `flush` readies it; a change asked for in that `ready` chains in the same call (cap 64). The new scene draws that frame and processes the next. Survive: signal table and group index (minus old nodes), quit flag, `frame()` / `time()`, every `SceneLoop` setting. Errors keep the old scene, remove what the builder left, and go to `SceneLoop::take_scene_error()` (+ stderr); new `SceneError::SceneChange(String)` for no `ClassDB` / `AssetServer` or a bad builder root. **Changed from the plan:** not only `change_scene(path)`: a `PackedScene` and a builder too, so a level number can be passed. Not done: persistent nodes across a change; freeing physics bodies on finalize. Tests: `crates/ember-scene/tests/scene_change.rs` (18). Decision: [[v0.2-50-design-decisions#ADR-054: Runtime scene change|ADR-054]]; delta: [[v0.2-21-ember-scene]] §4. Based on `main` (PR #14 merged). **Left for you:** `make pre-push`, then push.

## G2 — Moon Gate on nodes (1.5 sessions) — ✅ done (2026-12-02)

> [!note] As built
> `games/moon-gate` gains a binary, `src/scene.rs` and its scenes. One level = one `.escene` (`scenes/levels/1-01`, `1-02`, `2-01`: the G1 drafts First Light, Two Lanterns, Heavy Stone). The root is a `Courtyard` (exports `title`, `par`). Its children are `Board`, a `TileMap` (ADR-053: `#` `.` `=` `x`, 48 px cells, `tile_set: "courtyard.etileset"`, procedural colours), and one node per piece: `Spirit`, `Lantern`, `Gate`, `Stone`, `Pool` (`pair`). Each piece exports `position`, the top-left of its cell. `read_level` turns the scene back into the G1 ASCII board (an empty cell reads as wall; a piece sits on floor or wall, so a gate can stand in the courtyard wall), so the rules, solver and par check stay one code path. In `ready` the `Courtyard` gives the board its tile set, reads the level and places the pieces; each move syncs the nodes (lantern `lit`, gate `open`, stones, torn bridges). Input comes from `actions.ron` (arrows/WASD + swipe, Z/U/Backspace undo, R restart, Enter/Space next, Escape quit), and `next` after a win calls `change_scene_with` (ADR-054) to build the following level, wrapping around after the last. The 480×480 canvas uses a virtual resolution, with the HUD drawn by `ember_stdlib::text`. Editor: `examples/edit.rs`. `make edit`'s `GAME_SCENE` now falls back to the first `scenes/levels/*.escene`, so `make edit GAME=moon-gate` opens 1-01 and `GAME_SCENE=games/moon-gate/scenes/levels/1-02.escene` opens another. **Changed from the plan (decided 2026-12-02):** levels hold the pieces as **plain class nodes**, not `instance:` entries. The editor's `Document` builds without an `AssetServer`, and resave writes nested nodes inline. `scenes/pieces/*.escene` are the templates. A test shows a level written with `instance:` reads the same board, so V3.3 switches the levels over when the editor keeps instances. Tests (19 new, 54 in the crate): `tests/level_scenes.rs` (each `.escene` solvable in exactly its `par` export and replays to a win; same boards as the G1 drafts; files on disk = `LEVEL_FILES`; tile set covers the board; piece templates; the `instance:` form; bad boards), `tests/scene.rs` (`SceneLoop` on mocks: slide, light, gate, undo, restart, push, all 3 levels played through with the scene change, HUD, quit), `tests/editor.rs` (every level and piece opens and saves byte-for-byte, `par` / `title` / `position` editable, a moved lantern saves, reloads and changes the board, the preview draws board and pieces). `ember-editor/tests/lossless.rs` lists the 8 new scenes. No engine change. **Left for you:** play `cargo run -p moon-gate` and `make edit GAME=moon-gate`, then `make pre-push` and push.

## V2.3 — `AnimatedSprite`, `SpriteFrames`, stdlib `Tween` (1.5 sessions) — ✅ done (2026-12-02)

> [!note] As built
> New module `ember_scene::sprites`. `SpriteFrames`: an optional sheet `texture`, `frame_size`, `columns` (default 1), `spacing`, `margin`, and named `SpriteClip`s (`frames`: sheet frame numbers, row-major from 0; `fps`; `loop`, default true; `color` for the fallback rect); `.esprites` RON file, an `Asset` (data only), `load_texture`; `validate` refuses a non-positive frame size, 0 columns, an empty / duplicate clip name, no frames, a non-positive `fps`. `AnimatedSprite`, the second built-in node (class `"AnimatedSprite"`): exports `position` (top-left), `scale`, `frames` (path), `clip`, `frame`, `playing` (autoplay in a scene), `speed_scale`, `flip_h`, `flip_v`, `tint`, `visible`, `z`; `play` / `pause` / `stop` / `restart` / `set_frame`, `frame()`, `sheet_frame()`, `advance(dt)` (frame remainder kept; long `dt` wraps a loop, finishes a one-shot in one step). A one-shot emits `AnimationFinished { node, clip }` from `process` and sets `is_finished()`. Draws the frame's sheet region (flips mirror the source rect), or a colour rect without a texture. New `ember_stdlib::tween`: `Ease` (14 curves, serde), `Lerp` for `f32` / `Vec2` / `Color`, `lerp` / `ease`, `Tween<T>` (`delay`, `ease`, `Repeat::{Once, Yoyo, Loop, PingPong}`, `tick` → finished-this-tick, `value`, `progress`, `restart`, `finish`, `retarget`, `Tween::pulse`). **Changed from the plan:** no sequence / parallel helper (no game needs one; `delay` staggers); clips are frame numbers, not atlas `(col, row)` pairs. Jade Garden's `animation.rs` is deleted: it only used `EaseOut`, now `Ease::QuadOut` (same curve). No editor change: the inspector shows the exports generically, as for `TileMap`; no `.escene` file in the repo uses the class yet. Not done: per-frame durations, reverse playback, centre anchoring, a clip preview in the editor. Tests: `crates/ember-scene/tests/animated_sprite.rs` (21: file parse / write / regions / 11 refused files / asset load, timing, loop wrap, one-shot finish, play / pause / stop rules, speed scale, the signal in a `SceneLoop`, drawing with and without a texture and flips, `.escene` load, lossless resave and `from_tree`), `crates/ember-stdlib/tests/tween.rs` (23: endpoints, clamping, monotonicity, symmetry, overshoot, serde, lerps, delay, yoyo, loop without drift, ping-pong, pulse, bad durations and `dt`) plus a doc test. Decision: [[v0.2-50-design-decisions#ADR-057: `AnimatedSprite`, `SpriteFrames` and stdlib `Tween`|ADR-057]]; deltas: [[v0.2-21-ember-scene]] §5, [[v0.2-30-escene-format]] §3, [[v0.2-ember-stdlib]] §2. **Left for you:** `make pre-push`, then push.

## V2.4 — Web platform: storage + shared web build (1 session) — ✅ done (2026-12-02)

> [!note] As built
> Added to the plan on 2026-12-02 for a new commercial incremental game shipping on itch.io (built on its own branch); ran in parallel with V2.3. New module `ember_stdlib::storage`: `Storage::new(namespace)` / `in_dir(namespace, dir)`, `get` / `set` / `remove` / `contains` (strings), `load::<T>` / `save::<T>` (RON), `web_key`, `path`, `is_valid_key` (1–64 of `[A-Za-z0-9._-]`, no leading `.`). Native: `<dir>/<key>.ron` (`dir` = working dir by default). Web: `localStorage["{namespace}:{key}"]` through the miniquad plugin `crates/ember-stdlib/web/ember_storage.js`, moved from accretion and bumped to version 2 (`ember_storage_len`: no read cap). The FFI and the `ember_storage_crate_version` export are defined once in stdlib; the export was checked in the wasm32 release binaries of accretion, jade-garden, bore-inc and pagoda (pagoda never calls `storage`): rustc exports upstream `#[no_mangle]` symbols, so games reference nothing. New `scripts/build-web.sh <crate> [--out] [--assets]… [--exclude]… [--copy]… [--no-opt]` (target, release build, `mq_js_bundle.js` from registry → `target/web-cache/` → download, shell + plugin + assets, `wasm-opt`, report; refuses a shell that does not load `ember_storage.js` after `mq_js_bundle.js`); the four `tools/build-web.sh` are wrappers, `make web GAME=x` unchanged. Every `web/index.html` loads `ember_storage.js`. accretion's `save.rs` uses `Storage` (same `accretion:save` key, RON); jade-garden and bore-inc persist web progress (`<slug>:progress`), native paths unchanged. **Changed from the brief:** plugin version 2 (not 1) for the length call; native files ignore the namespace (games separate by directory, keeps accretion's `save.ron`). Not done: pagoda's in-memory best score; moon-gate untouched. Tests: `crates/ember-stdlib/tests/storage.rs` (12). Decision: [[v0.2-50-design-decisions#ADR-058: Cross-platform storage and a shared web build|ADR-058]]; delta: [[v0.2-ember-stdlib-storage]]; guide: [[Browser Build (WASM)]]. All four web games built with the new script. **Left for you:** `make pre-push`, try a web save across a reload (`make web GAME=accretion && make web-serve GAME=accretion`), then push.

## V2.5 — Persistent nodes across a scene change (1 session) — ✅ done (2026-12-05)

> [!note] As built
> A persistent node is the top of a floating subtree kept in a new `NodeTree::persistent` list, in the order nodes were made persistent. **Marked from code only:** `NodeTree::make_persistent(id)` (detaches an attached node; again = no-op) and `ctx.make_persistent(id)` (queued, applied at flush, so a boot node can spawn its `Progress` and mark it). Lookup by name: `ctx.persistent::<T>("Progress")` / `persistent_mut`, and on the tree `find_persistent`, `persistent::<T>`, `persistent_mut::<T>`, `persistent_nodes`, `is_persistent`. Every pass (`ready`, `physics_process`, `process`, `draw`) walks the persistent subtrees first, then the scene, so a persistent node draws under it. `apply_scene_change` finalizes every old node except the persistent subtrees (state, `ready` flag, groups, signal handlers kept; deferred emits still dropped); a failed change only removes what the builder made. Removed only by `remove` / `ctx.despawn` / `clear`. Refused: the root (`IsRoot`), a second persistent node of the same name (new `SceneError::DuplicatePersistent`), attach / reparent of one (new `SceneError::IsPersistent`), `set_root` on one (ignored), a builder returning one. **Settled by the ADR:** no `persistent: true` in `.escene` (a scene loaded twice would build two; autoloads belong in v0.3's project file, ADR-067), so `packed.rs` is untouched. Editor Play needs no change: a persistent node made in Play lives in the play tree, dropped on Stop. Not done: a persistent node drawing over the scene (canvas layers); Moon Gate's `Progress` (G4). Tests (10): `crates/ember-scene/tests/persistent_nodes.rs` (9: survives a chain of 4 changes, keeps groups and handlers, `ready` once, order before the scene, removed by `remove` and by `ctx.despawn`, a failed change leaves it alone, boot scene via `ctx.make_persistent`, the refusal rules, `clear`), `ember-editor/tests/play.rs` +1. Decision: [[v0.2-50-design-decisions#ADR-059: Persistent nodes across a scene change|ADR-059]]; delta: [[v0.2-21-ember-scene#6. Persistent nodes|v0.2-21-ember-scene §6]]. **Left for you:** `make pre-push`, then push.

## V3.0 — Editor spec delta (0.5 session) — ✅ done (2026-12-02)

> [!note] As built
> New [[v0.2-ember-editor]], listed in [[v0.2 Spec Index]]. **Part A, as built** (§1–8): entry point and `EditorConfig` (ADR-039), `Document` and lossless save, the five `Command`s (ADR-045), property kinds and the inspector's editors (ADR-049), the panel tree and its signals, shortcuts and the close prompt, the preview camera and pick (ADR-040), the test files, and the 7 limits after G2. **Part B, to build:** §9 tile brush (`Command::SetCells`, one per stroke; Paint / Erase / Pick; ADR-055), §10 Play / Stop (a separate play tree from `to_scene()`, the document untouched; F5; ADR-056), §11 scene picker + instances (`Document::open_with` and an `AssetServer`, resave keeps `instance:` with overrides only, instance contents locked in v0.2, `AddInstance`; ADR-059 if `ember-scene` needs one, since 057 / 058 are taken). Each section lists its **open** points for its ADR: where the editor gets a tile set, map resize, Alt key (missing from `ember-input`), how the play tree is stepped, muted audio. Found while writing: `Array` properties (a `TileMap`'s `rows`) are read-only in the inspector. Discrepancy #16 closed (the typo was already gone). [[ember-editor]] links the spec. No code.

## V3.1 — Editor tile brush (1.5 sessions) — ✅ done (2026-12-02)

> [!note] As built
> `Document`: `paint_cell` paints live and opens a stroke, and `end_stroke` records it as **one `SetProperty` on the map's `rows`**. `paint` does a whole stroke in one call; also `pick_cell`, `tile_map(s)`, `is_painting`. Any other edit, undo or save closes an open stroke first. New errors `NotATileMap`, `UnknownTile`. `resolve_tile_sets` (after `open` and `ready`) reads a map's `.etileset` from the scene's folder or one above it (Moon Gate: `scenes/courtyard.etileset` for `scenes/levels/*`); colours only, and a set the game gives in `ready` is kept. Window: new `app::palette` panel over the bottom of the preview while a `TileMap` is selected, with tools Select / Paint / Erase / Pick and a swatch + button per tile. Left drag paints, right drag erases, Pick takes a cell's tile, and the gap between frames fills in (Bresenham). The hovered cell is outlined, and the shortcuts are B / E / I, with Escape returning to Select before it means quit. **Settled from the V3.0 spec:** no `Command::SetCells` (`SetProperty` on `rows` reuses undo and save); tile sets from disk, not an `AssetServer` (V3.3 may route them through one); no resize; Pick tool instead of Alt+click. Tests: `ember-editor/tests/tile_brush.rs` (9), `app_brush.rs` (7), Moon Gate `editor.rs` +1 (a painted wall saves and the level reads it); new fixture `ember-editor/tests/fixtures/brush/` listed in `lossless.rs`. Decision: [[v0.2-50-design-decisions#ADR-055: Editor tile brush|ADR-055]]; spec [[v0.2-ember-editor]] §9 rewritten as built. **Left for you:** paint in `make edit GAME=moon-gate`, then `make pre-push` and push.

## V3.2 — Editor Play / Stop (1 session) — ✅ done (2026-12-03)

> [!note] As built
> New `ember_editor::play`: `PlaySession::start(doc, action_map, rendering)` builds a **separate** `NodeTree` from `Document::to_scene()` with `Document::classes()` (new), readies it and applies a scene change asked for in `ready`; `frame(dt, rendering, classes)` steps it in the `FrameStepper` + `SceneLoop` order (physics at `FIXED_DT`, `process`, scene change) and returns `PlayStep::{Running, Quit, Failed}`; muted `MockAudio`, fresh `LinearPhysics`. `EditorApp`: `play` / `stop` / `is_playing` / `play_session`, `with_action_map`; F5 or the toolbar's new Play / Stop button; Escape and the game's `quit` stop play, not the editor; the close button stops then prompts as usual; panel requests dropped and editing buttons greyed while playing; the outline / inspector keep showing the document. Input: `app::canvas_input` maps mouse and touch through the preview camera; the game's `ActionMap` resolves actions (`EditorConfig::with_action_map`; Moon Gate's `examples/edit.rs` passes its map). Drawn by `preview::draw_play`, clipped to the viewport, green frame. Tile sets read beside the scene also in Play (`document::resolve_tile_sets_in`). Errors: "Cannot play: …" (stays in edit mode) / "Play stopped: …"; new `EditorError::Play`. **Found and fixed:** while playing, arrows moved UI focus and Enter clicked the focused toolbar button (Stop) — new `ember_ui::UiRoot::set_keyboard(bool)` keeps keys, text and gamepad from a UI's controls (pointer still works); the editor turns it off while playing. **Settled from the V3.0 spec:** stepped by its own session (a nested `SceneLoop` owns its renderer); outline stays the document's; muted with no toggle. Not done: pause / step-frame, sound toggle, play-tree outline. Tests (17): `ember-editor/tests/play.rs` (13), `ember-ui/tests/input.rs` +1, Moon Gate `tests/editor.rs` +3 (1-01 played to a win in par, Enter → 1-02 via the scene change, Stop leaves the file byte-identical; Escape; HUD drawn). Decision: [[v0.2-50-design-decisions#ADR-056: Editor Play / Stop|ADR-056]]; spec [[v0.2-ember-editor]] §10 rewritten as built. **Left for you:** press F5 in `make edit GAME=moon-gate` and play a level, then `make pre-push` and push.

## V3.3 — Editor scene picker + instances (1 session) — ✅ done (2026-12-05)

> [!note] As built
> **`ember-scene`:** `NodeOrigin` gains `instance` (an `InstanceOrigin`: the path and the nested root as built) and `owner` (the outermost instance root a nested node belongs to), filled by the new `instantiate_tracked_with(classes, source, tree)`. `resave` writes an instance root back as `instance:` with only its overrides (new `SceneWriter::write_instance`) and skips owned nodes; `from_tree` still writes inline. New `SceneSource` trait (`AssetServer`, and a new in-memory `SceneSet`); `instantiate_with` takes `&dyn SceneSource`. `instantiate_instance(path, …)` builds one instance for a host scene and refuses a cycle back to it. **`Document`:** `open_with(path, classes, AssetServer)` / `from_scene_with`; classes in an `Arc` (`shared_classes`); `instance_of`, `is_locked`, `owner_of`; `add_instance(parent, path, position)` → `Command::AddInstance`; owned nodes refuse edits and nothing goes under an instance (`EditorError::Locked`, `NoAssets`); `OutlineRow::{instance, locked}`; Play builds instances and resolves path scene changes. **Window:** `EditorConfig::scene_root` (default: the `scenes/` folder above the scene), `list_scenes`, `default_scene_root`, `scene_rel_path`; the left dock's new **Scenes** tab (toolbar **Open**, File › Open Scene…, Ctrl+O) lists every `.escene` twice, **Open** and **Place**; a dirty switch asks in the quit dialog ("Save and open"); Place arms one click in the preview, snapped to the map cell's top-left (hover outline, Escape cancels); owned rows greyed, a click on one selects its instance root, the inspector says "instance of …". **Moon Gate:** the 3 levels place their pieces as `instance:` entries, the game resolves them from `scene::pieces()` (a `SceneSet` of the embedded piece files), the editor tests open levels with an `AssetServer`. **Settled from the V3.0 spec:** ADR-060 (not 059, reserved for V2.5); the picker is a dock tab, not a dialog; placed instances go under the root, not the selection; a `SceneSet` so the game keeps no file-system dependency (web / mobile, G5). Tests (19 new): `ember-editor/tests/instances.rs` (9), `app_scenes.rs` (6), `ember-scene/tests/packed_scene.rs` +1, Moon Gate `level_scenes.rs` (the G2 `instance:` test replaced by one over every level) and `editor.rs` +1 (a placed stone); fixtures `tests/fixtures/{instances,cycle}/` listed in `lossless.rs`. Decision: [[v0.2-50-design-decisions#ADR-060: Editor scene picker and instances|ADR-060]]; spec [[v0.2-ember-editor]] §11 rewritten as built; format delta [[v0.2-30-escene-format#4. Instances kept on resave|30 delta §4]]. **Left for you:** `make pre-push`, try the Scenes tab in `make edit GAME=moon-gate` (open 1-02, place a stone, Ctrl+Z, save), then push.

## G3 — Moon Gate chapters 1–2, art, animation, sounds (2 sessions) — ✅ done (2026-12-05)

> [!note] As built
> **Levels:** 17 `.escene` levels, **8 in chapter 1** (Courtyard: 1-01 … 1-08, par 3 → 11) and **9 in chapter 2** (Garden: 2-01 … 2-09, par 8 → 13); chapter 3 (G4) adds 8 for the plan's 25. The G1 drafts 1-01, 1-02, 2-01 and 2-02 kept their boards; the 13 others were picked from a throwaway random search (solver over random boards; chapter 2 kept only boards where every stone is needed for par), then named. Each was made by the new `examples/import_level.rs` (`cargo run -p moon-gate --example import_level -- <id> "<title>"`, board on stdin), which drives the editor's own `Document`: writes an all-floor board, paints the walls in one tile-brush stroke (ADR-055), places every piece as an `instance:` snapped to its cell (ADR-060), names them, sets `title` and `par` (the solver's optimum) and saves; re-importing 2-01 gives its file byte for byte. `LEVEL_FILES` lists the 17; `ember-editor/tests/lossless.rs` lists the 14 new files. **Art** (open question 2, decided 2026-12-05: procedural ink-wash): new `src/art.rs`. Textures painted pixel by pixel into `Image`s with periodic value noise (seamless tiles) and uploaded once: the board atlas (paper flagstone, dry-brush ink wall, paper bridge, torn hole), the spirit's 6 idle frames, the flame's 4 flicker frames. Vector strokes for the night backdrop (ink sky, stars, moon with a drifting cloud, two ridges, mist), the board's shadow and mount, lantern (cord, lacquer body, ink ribs, caps, tassel, halo), moon gate (ring, lattice fading as it opens, moonlight), stones (grey washes, moss), pools (rippling rings). A `Kit` (tile set, `SpriteFrames`, sounds) is made in the first level's `ready` and handed on by the scene change, so nothing is made twice; the `.etileset` keeps its colours for the editor's own preview, the game's set adds the atlas. **Animation:** new `src/anim.rs`. A `Motion` turns one move's `Event`s into delayed `Tween`s (stdlib, ADR-057): consecutive steps are one `QuadOut` slide (0.06 s + 0.05 s per cell); a lantern lights (with a flare) when the spirit reaches the cell beside it (the eased slide inverted); pools shrink and regrow the spirit; a push moves the stone where the slide stops; the gate opens over 0.6 s; the win shrinks the spirit into the gate. The rules apply the move at once; pieces carry view-only fields (`offset`, `scale`, `dark`, `flare`, `opening`, zero / at rest), so a piece moved in the editor draws at its `position`. **Input never waits:** a move, undo or restart first finishes the running motion (`Motion::finish`). Spirit and flames are `AnimatedSprite`s (`idle` 7 fps, `flicker` 9 fps, each flame on its own start frame) owned by the piece and drawn as a placed copy. **Sounds:** new `src/sound.rs`, synthesized at start-up as 16-bit WAVs (no files): step (brush swish), push (thud + grind), light (bell; the lantern's index picks a note of C D E G A), teleport (glide), gate (gong), win (arpeggio), loaded through `AudioServer`; a skipped motion still sounds its gate and win, not its steps. **Also:** a level opened in the editor finds its index by title (`scene::level_index`), so Enter after a win in Play goes to the right next level; the HUD title has a shadow. No engine change (no ADR, no CHANGELOG line). Tests (85 in the crate, 26 new): `anim` (8: inverse ease, slide, light timing, push, pool, win, finish, tear), `art` (3: seamless noise, sheets), `sound` (3: every clip, determinism, WAV header), `level_scenes` +4 (chapters complete, titles unique and found, chapter 2 needs its stones, par climbs), `scene` +7 (kit made once and handed on, a move animates then rests, **animation never blocks input**, a pushed stone slides, **moves play their sounds**, a skipped motion keeps its milestones, **every level won in par with its sounds**), `editor` +1 (**every level opened as `make edit` does plays to a win with F5**, Enter goes to the next one, Stop leaves the file byte-identical) and the lossless resave of all 17 levels. **Not done:** the menu, level select, stars, persistence and chapter 3 (G4); a sound toggle; the editor leaks the three small textures each time it opens a scene or presses F5 (no `exit` hook to free them). **Left for you:** play `make edit GAME=moon-gate` (F5, a few levels, Enter to the next) and `cargo run -p moon-gate`, then `make pre-push` and push.

## Definition of done (v0.2.0)

- Every feature in the "In" table has an ADR, tests (headless on mocks), a `CHANGELOG.md` line, and a spec note (a new `10 Engine Spec v0.2/` folder holds the deltas against v0.1; v0.1's files stay frozen).
- Game 18: ≥ 25 levels, all made with the editor, all proven solvable in par by the test; native + web; played by you before each push.
- No game regressed: `make pre-push` green, the deprecated `Cooldown` aliases gone.
- The v0.2 spec has an editor file (V3.0), and the ported games use the v0.2 APIs instead of their own copies (V4).
- Tag `v0.2.0`.

## Open questions

1. ~~**Game 18's name** (and slug). Fits the Chinese-themed line (Zhuo Ji, Jade Garden, Pagoda, Taiji)?~~ **Decided 2026-11-27: Moon Gate** (月门), slug `moon-gate` — picked from Moon Gate, Denglong, Yuan Xiao, Ink Lantern. Hub: [[Moon Gate]].
2. ~~**Art**: procedural ink-wash (as Pagoda, no asset work) for the whole game, or drawn sprite sheets from G3 on? Drawn art tests `AnimatedSprite` harder.~~ **Decided 2026-12-05: procedural ink-wash**, everything drawn in code with no image files (G3). `AnimatedSprite` still plays real sheets: their frames are painted into textures in code (`games/moon-gate/src/art.rs`).
3. ~~**Groups** in V1.2: add them now (spec deferred them to v0.2), or wait until a third user appears (Rule of Three)?~~ **Decided 2026-11-28: add them now**, in V1.2 (ADR-051); this replaces the earlier "wait" answer.
4. **Mobile**: swipe only, or also on-screen arrows (as Pagoda's shell has a tap button)?
