---
title: "Next Phase Plan — Engine v0.3 Architecture"
aliases: ["v0.3 plan", "Engine v0.3 plan"]
tags: ["ember/progress", "ember/plan", "ember/v0.3"]
created: "2026-12-04"
phase: "v0.3 (A0–A4 engine · T1–T7 games)"
estimate: "≈ 19 sessions"
status: "draft — A0 done; the rest starts after v0.2.0 is tagged"
---

# Engine v0.3 — one clean architecture

> [!summary] Goal
> v0.2 made games *made* with Ember. v0.3 makes Ember **simple to explain**: one backend, one runtime model, four layers, one way for nodes to talk.
> 1. **macroquad stays** the only backend — no wgpu, no kira ([[v0.3-50-design-decisions#ADR-062: macroquad is the only backend|ADR-062]]).
> 2. **The node tree is the only runtime model** — no ECS, no hybrid, no event bus ([[v0.3-50-design-decisions#ADR-063: The node tree is the only runtime model|ADR-063]]).
> 3. **Clean up the engine** so the picture in [[v0.3-01-architecture]] is true: transform hierarchy, `ember-stdlib` dissolved into its proper layers, one collision path.
> 4. **Games follow the model:** the 16 games that are one big node become real trees.
>
> **Proof:** every game imports `ember` only, has no node class over ~600 lines, and its root node only wires children; Bullet Hell holds its frame budget at peak bullets as a tree; `make pre-push` green.
>
> Direction chosen by the user on 2026-12-04: keep macroquad, drop wgpu / kira and the NodeTree + ECS + event-driven mix ([[Refactor Research Recap 2026-12-02|research brief]] archived as rejected).

## Where we start (2026-12-04)

| Area | State |
|---|---|
| v0.2 | Not closed: V3.3, V2.5, G3, G4, V4, G5 (tag `v0.2.0`) remain — [[Next Phase Plan — Engine v0.2 & Game 18]]. **v0.3 rounds after A0 start once `v0.2.0` is tagged.** |
| Crates | 12 crates, ~35k lines. Largest: `ember-scene` 8.5k, `ember-editor` 7.7k, `ember-ui` 5.3k, `ember-stdlib` 3.9k. ([[Crates MOC]] is stale — refreshed in A4.) |
| Games | 19 crates. Real trees: **ember-wars** (6 node classes), **moon-gate** (6), **pong** (4). The other 16 are **one node** wrapping their pre-engine loop. |
| Architecture debt | `ember-stdlib` at L1 uses servers (ADR-046) and duplicates scene types (`Transform`, `Sprite`, `Tween`, `Collider`); positions are absolute (no transform hierarchy); two collision paths (stdlib `Collider` in 4 games, `PhysicsServer` / `LinearPhysics` in 1); games import 3–6 engine crates each. |

## What v0.3 is — and is not

**In:** the architecture spec, a transform hierarchy, `ember-stdlib` dissolved, one collision path, the facade as the only import, every game on a real tree, refreshed maps of the code.

**Out (decided, not deferred):** wgpu, kira / cpal, `ember_ecs` or any ECS, a NodeTree↔ECS bridge, an event bus, Lua or any scripting (ADR-005), an egui editor (ADR-034…036, 061).
**Out (not this version):** 3D, networking, gizmos / multi-select in the editor, a `Plugin` trait (ADR-014), Windows CI.

---

## Milestones and rounds

One round per session ([[Token Budget]] §2.1). Engine rounds (A) first, so game rounds (T) restructure each game once, on the final APIs.

| # | Round | Kind | Sessions | ADR | Unblocks |
|---|---|---|---:|---|---|
| **A0** ✅ | Architecture spec: [[v0.3-01-architecture]], ADR-062 / 063, this plan, the brief archived | docs | 0.5 | 062, 063 | all |
| **A1** | Transform hierarchy: local position / rotation / scale on 2D nodes, global derived; `Sprite`, `AnimatedSprite`, `TileMap`, UI and the editor adopt it; `.escene` positions read as local (all existing scenes are flat, so they load unchanged) | engine | 2 | 064 | A2, T* |
| **A2** | Dissolve `ember-stdlib` (table in [[v0.3-01-architecture#4. Where `ember-stdlib` goes (A2, ADR-065 — proposed, settled in the round)\|§4]]): move each module, the `ember` prelude re-exports them, games switch imports, the crate is deleted; `xtask` layers updated | engine + games | 2 | 065 | A3, T* |
| **A3** | One collision path: stdlib `Collider` shapes merge into `PhysicsServer` / `LinearPhysics` (or the reverse — settled by the ADR); the 4 users switch | engine | 1 | 066 | T2, T3 |
| **A4** | Facade only: every game depends on `ember` alone; [[Crates MOC]], [[ember-stdlib]] note archived, crate notes refreshed; [[01-architecture]] marked superseded by the v0.3 note | engine + docs | 1 | — | T* |
| **T1** | **Breakout** as the small reference tree: `Paddle`, `Ball`, `Brick` (group), `Hud`; `BrickBroken` / `BallLost` signals; `rules.rs` for scoring | game | 1 | — | T2–T7 |
| **T2** | **Bullet Hell** as a tree with `BulletPool` (rule 5) + a frame-time test at peak bullets: the proof that ADR-063 needs no ECS | game | 1.5 | — | — |
| **T3** | Arcade: **snake, asteroids, air-hockey** | games | 2 | — | — |
| **T4** | Turn-based: **memory, simon, minesweeper, freecell** | games | 2 | — | — |
| **T5** | Puzzle / board: **taiji, pagoda, zhuo-ji** | games | 2 | — | — |
| **T6** | Larger: **accretion, jade-garden, scaling-law** | games | 2.5 | — | — |
| **T7** | Close: review ember-wars / moon-gate / pong against the six rules, `CHANGELOG.md`, tag `v0.3.0` | release | 1 | — | — |
| | **Total** | | **≈ 19** | | |

T3–T6 are independent of each other (different `games/<slug>`), so they can run in parallel sessions once T1 sets the pattern. **bore-inc** is abandoned and stays one node (open question 1).

## Round notes

- **A1 — transform hierarchy.** Today a child's `position` is absolute, so moving a parent doesn't move its children, and games carry offsets by hand. Godot's `Node2D` model: `position` / `rotation` / `scale` are local, `global_transform()` is derived and cached per frame. Tests: nested positions, reparent keeps global (or local — ADR picks), draw order unchanged, editor inspector edits local. Spec delta against [[21-ember-scene]] and [[30-escene-format]].
- **A2 — `ember-stdlib` dissolved.** One commit per module moved, each with its tests; then one commit per game import switch; the crate removed last. Behaviour unchanged; `make pre-push` green after each step. ADR-046 is superseded.
- **A3 — one collision path.** Decide which side survives from the games that use each (4 games on `Collider`, 1 on `LinearPhysics`); the other becomes an adapter or goes.
- **T rounds — the recipe** (each game, one commit per step): (1) pull pure rules into `rules.rs` with tests; (2) split the big node into child nodes along what is *on screen* (rule 1); (3) replace parent-reaching and shared flags with signals up / calls down (rule 2); (4) many-small-things become pool nodes (rule 5); (5) the root keeps only wiring; (6) where the structure is static, move it into `scenes/main.escene` so `make edit` opens it. Behaviour and existing tests unchanged; the game is played by you before each push.

## Definition of done (v0.3.0)

- [[v0.3-01-architecture]] describes the code as built (status flipped from *target*); ADR-062…066 accepted.
- No `ember-stdlib`, no ECS crate, no second backend in the workspace; `make layers` / `make macroquad` green.
- Every game (except bore-inc) depends on `ember` only, follows the canonical layout, and passes the six-rule review in T7.
- Bullet Hell's frame-time test passes at peak bullets.
- `make pre-push` green; `CHANGELOG.md` has a 0.3.0 section; tag `v0.3.0`.

## Open questions

1. **bore-inc**: leave it as one node (abandoned jam game), restructure it in T6, or remove it from the workspace?
2. **ember-wars, moon-gate, pong**: already trees — only review them in T7, or give each a full pass?
3. **Web builds in T rounds**: re-check each game's web build after its restructure (adds ~0.1 session per game), or once in T7?
4. **A2's deprecation**: delete `ember-stdlib` in one go (no outside users), or keep a re-export shim for one version?

Live checklist: [[Roadmap Tracker]] · decisions: [[v0.3-50-design-decisions]] · spec: [[v0.3 Spec Index]] · how we work: [[Token Budget]], [[Commit & Push]].
