---
title: "Refactor Research Recap 2026-12-02"
tags: ["ember/research", "ember/archive", "ember/rejected"]
aliases: ["Research Recap", "Godot-inspired refactor brief"]
generated: "2026-12-02"
archived: "2026-12-04"
---

# Refactor research recap (2026-12-02)

> [!failure] Rejected — archived 2026-12-04
> The user dropped this brief's direction on 2026-12-04, when v0.3 was planned. **Don't build from it.**
> - **wgpu and kira: no.** macroquad stays Ember's only backend — [[v0.3-50-design-decisions#ADR-062: macroquad is the only backend|ADR-062]].
> - **NodeTree + ECS hybrid (and any mix with an event bus): no.** The node tree is Ember's one runtime model — [[v0.3-50-design-decisions#ADR-063: The node tree is the only runtime model|ADR-063]].
> - Lua scripting and an egui editor were never adopted either: ADR-005 and ADR-034…036 still stand.
>
> The live plan is [[Next Phase Plan — Engine v0.3 Architecture]]. This note is kept as history only.

> [!note] Original banner (2026-12-02)
> This is an outside research brief, given by the user on 2026-12-02 and kept **as received** below (§ [[Refactor Research Recap 2026-12-02#The recap as received|The recap as received]]). It proposes a v0.3+ direction: wgpu rendering, kira audio, Lua scripting, an egui editor, and a NodeTree + ECS hybrid runtime.
> **Nothing in it is adopted.** Several points contradict accepted ADRs, and some of its facts describe the code before v0.1.

## Reconciliation with the vault

Checked against `main` at `649da2c` (after PR #16) on 2026-12-02.

### Facts that are out of date

| The recap says | On `main` |
|---|---|
| The README is obsolete; don't trust it | True when written. The README is rewritten for the engine as it is in PR #17 (`claude/readme-update`, open). |
| `ember-stdlib` still depends on macroquad; 16/17 games use it (migration debt) | Not since Phase 8 (0.1.0): `ember-stdlib` has no macroquad dependency, and no game imports macroquad (`make macroquad` checks it). See [[Roadmap Tracker]] Phase 8. |
| `ember-ui` is a 4-line stub | ~2,960 lines: `Button`, `Label`, `Panel`, `Image`, `VBox`/`HBox`, `ScrollContainer`, `TextInput`, themes, `UiRoot` (ADR-034…036, Phase 5). Games and the editor use it. |
| `ember-editor` is a placeholder | ~2,570 lines: opens, edits and saves `.escene` losslessly, add/remove/rename/reparent with undo/redo, typed inspector, panels, click-to-select preview. Phase 9 has 9 of 10 boxes; the last is Moon Gate's G2. |
| ~32 failing tests; clippy not green | Stale numbers from the old README. The full gate (`make pre-push`) passed when Phase 8 closed (2026-11-27). |
| 17 games, 16 playable | 18: the 17 ported games plus **Moon Gate** (Game 18, rules only so far). |
| "5-layer model (L1→L4)" | Four layers, L1 Core → L4 Main ([[Crates MOC]]), checked by `make layers`. |
| Its Phase 0: stabilise tests and clippy, freeze stdlib | Already done in v0.1. Also, its "Phases 0–5" clash with the vault's roadmap Phases 0–9 ([[40-roadmap]]); if any of it is adopted, the rounds need other names. |

### Where it agrees or disagrees with accepted decisions

| Proposal | Existing decision | Fit |
|---|---|---|
| wgpu renderer `ember-render-wgpu`, macroquad kept as reference | [[50-design-decisions#ADR-003: macroquad for v0.1, wgpu deferred\|ADR-003]] (wgpu deferred to later), [[50-design-decisions#ADR-006: Trait crates + impl crates\|ADR-006]] (names `ember_render_wgpu` as a future impl) | ✅ Agrees. Already the planned route; v0.2 lists it as out, so v0.3+. |
| kira audio `ember-audio-kira` | ADR-006 (trait + impl crates) | ✅ Fits the seam; no ADR yet. |
| Keep `ember-servers` traits as the backend seam | ADR-006, ADR-016, ADR-017 | ✅ Agrees; `PhysicsServer` already exists with `LinearPhysics` (ADR-028). |
| Lua scripting via `mlua` behind a `ScriptServer` | [[50-design-decisions#ADR-005: Rust-only, no scripting language\|ADR-005]] rejects scripting, **Lua by name** (dynamic typing, runtime errors); [[00-overview]] §5.2 | ❌ Contradicts. Needs a new ADR that supersedes ADR-005. |
| Hybrid runtime: NodeTree for authoring, ECS for execution, all game systems on ECS | [[50-design-decisions#ADR-001: Scene tree over pure ECS\|ADR-001]]: tree as default, ECS as an *optional* `ember_ecs` crate for heavy simulation | 🟡 Partly. An optional ECS crate fits; moving every game's systems onto ECS goes beyond ADR-001 and against its turn-based argument. |
| Rewrite the editor as an egui + wgpu app | ADR-034…036, ADR-039, ADR-045: the editor is built on `ember-ui` (the engine's own UI) | ❌ Contradicts the dogfooding choice. Would drop `ember-ui` from the editor. |
| "Don't build UI before the editor"; `ember-ui` stub is fine | `ember-ui` shipped in Phase 5 and runs games' menus | ❌ Overtaken by events. |
| Type registry shared by inspector, RON and Lua | `ClassDB` + `#[derive(Node)]` / `#[export]` already drive the inspector and `.escene` (ADR-024, ADR-037, ADR-049) | 🟡 Exists already; Lua bindings would extend it, not replace it. |
| Don't extend `ember-stdlib`; migrate and delete it | ADR-046 lets stdlib use servers; v0.2 added `text` (V1.4) and plans `Tween` there (V2.3) | ❌ Contradicts the current plan. |

### If any of it is taken up

- Nothing changes for v0.2: the rounds G2 → G5 stand.
- At v0.3 planning, each proposal that is kept gets its own ADR (template: [[ADR Template]]): one superseding ADR-005 for scripting, one amending ADR-001 for an ECS crate, one for the editor's UI stack, one each for the wgpu and kira backends.
- The safest first step is the one already agreed: a wgpu `RenderingServer` alongside macroquad, with the 18 games as the non-regression suite.

## The recap as received

# Ember Engine — Complete Research Recap & Technical Brief

> **Audience**: Coding agent picking up this project.
> **Goal**: Refactor the existing Ember Rust game engine into a state-of-the-art, Godot-inspired engine.

---

## 1. Project Context

**Ember** is a Rust-native 2D/3D game engine, created by `titouanthd`, inspired by Godot's architecture. The project currently ships 17 games (16 playable) that serve as an informal test suite. The creator wants a **full refactor** into a modern, production-grade engine.

**Vision**: Build a "Godot but Rust-native" engine — scene-tree authoring model, server-based backend abstraction, visual editor, and embedded scripting — using modern Rust ecosystem crates.

---

## 2. Current State (Important: README is obsolete)

The public `README.md` describes an **outdated 3-layer architecture** (`ember-core` / `ember-stdlib` / `games/*`). **Do not trust the README.** The actual code lives in the `crates/` directory and the `ember-vault` documentation folder.

### Actual crates present
- `ember-core` — pure primitives (math, time, RNG, `Variant`, `Object`, `ClassDB`, `MainLoop` with headless runner)
- `ember-macros` — proc macros (minimal)
- `ember-stdlib` — **legacy** utility layer, still depends on `macroquad`; used by 16/17 games (migration debt)
- `ember-servers` — **key architectural piece**: defines `RenderingServer`, `AudioServer`, `PhysicsServer` traits (Godot-style server abstraction)
- `ember-render-macroquad` — concrete rendering backend (to be replaced)
- `ember-audio-macroquad` — concrete audio backend (to be replaced)
- `ember-input` — input snapshots + action mapping (RON)
- `ember-scene` — **most mature crate**: `NodeTree`, deferred spawn/despawn, deterministic signal ordering, frame snapshots on `NodeContext`, typed queries, node groups, scene-change at frame boundary
- `ember-assets` — type-driven asset loading, hot-reload for fonts/audio
- `ember-ui` — **stub** (4 lines)
- `ember-editor` — **placeholder** (recent commits show panel split, typed inspector, click-to-select preview WIP)
- `ember` — facade crate re-exporting everything

### Vault documentation (`ember-vault/`)
Contains versioned spec (v0.1 frozen, v0.2 deltas), numbered ADRs (Architecture Decision Records), a "Crates MOC" (map of content), and per-round progress tracking. **This is the authoritative source of design intent.**

---

## 3. Target Architecture

Retain Ember's existing **5-layer model (L1→L4)** with strict dependency rules (each layer only depends on lower layers). Replace outdated bricks.

### L1 · Core (keep unchanged)
- **`ember-core`**: math (`glam`), time, `Variant`, `ClassDB`, `MainLoop`, headless test runner. No graphics dependency.

### L2 · Servers + Backends (modernize)
- **`ember-servers`** *(keep — this is the crown jewel)*: traits only, no implementation.
- **`ember-render-wgpu`** *(new, replaces `ember-render-macroquad`)*: implements `RenderingServer` with `wgpu` (Vulkan/Metal/D3D12/WebGPU).
- **`ember-audio-kira`** *(new, replaces `ember-audio-macroquad`)*: implements `AudioServer` with `kira` (proper mixing/effects for games).
- **`ember-input`** *(keep)*.
- **`ember-scripting-mlua`** *(new)*: implements a `ScriptServer` trait with `mlua` (see §5).

### L3 · Scene + Assets (extend)
- **`ember-scene`** *(keep and extend)*: `NodeTree` remains the authoring/serialization layer. Add a **type registry** so editor inspector, RON serialization, and Lua bindings share one component definition.
- **`ember-assets`** *(keep)*: extend hot-reload to Lua scripts.
- **`ember-ecs`** *(new)*: internal ECS for runtime simulation (see §6). Isolated from `ember-scene`'s public API.

### L4 · Editor + Facade
- **`ember-editor`** *(rewrite)*: real `egui` + `wgpu` application — viewport, hierarchy, inspector, play/pause with scene snapshot.
- **`ember`** *(keep)*: facade re-exporting crates for games.

---

## 4. Key Technical Decisions & Rationale

### 4.1 Rendering: `wgpu` (not `macroquad`)
- `macroquad` hides the renderer — unacceptable for a "from scratch" engine targeting 3D and full control.
- `wgpu` is the de facto Rust standard: one abstraction to Vulkan/Metal/D3D12/OpenGL/WebGPU.
- Keeps `ember-servers` abstraction meaningful: you can swap backends without touching scene code.
- **Migration strategy**: keep `macroquad` backend temporarily as a reference implementation while `ember-render-wgpu` is built. Run all 17 games against both for non-regression.

### 4.2 Editor: `egui`
- Most mature immediate-mode UI in Rust.
- Integrates with `wgpu` via **`egui-wgpu`** — editor UI and scene render in the **same `RenderPass`**, single window, no compositor hacks.
- Precedent: **Ymer** (`Bevy` + `wgpu` + `egui`) proves this trio works for a full editor (hierarchy, inspector, gizmos, play/pause with scene snapshot).
- Editor features to build:
  - **Viewport**: scene rendered to a `wgpu` texture, displayed in an `egui` panel.
  - **Hierarchy**: derived from `NodeTree`.
  - **Inspector**: dynamically generated from the type registry.
  - **Play/Pause**: snapshot editable scene → run in a temporary world → restore on stop.

### 4.3 Scripting: **Lua** via `mlua` (NOT Rhai, NOT Lia)
- **Rhai is rejected**: performance collapses on loops and complex per-frame scripts (AST-walker/bytecode VM). Developers report severe bottlenecks and rewrites in Rust. Its "pure Rust" purity is undermined by `unsafe` hacks when exposing complex references (e.g. `NodeTree`). Fine for rule engines, wrong for gameplay scripting.
- **Lia is rejected**: abandoned, nightly-only, experimental — not production-grade.
- **Lua wins**:
  - Industry standard (Roblox, LÖVE, Defold, etc.).
  - Users already know it; familiar tooling (LSP, formatters).
  - **LuaJIT** via `mlua` gives top-tier script performance.
  - `mlua` is actively maintained, supports Lua 5.1–5.5, LuaJIT and Luau via feature flags.
  - **Precedent**: *Quasar* engine (FOSS Hack 2026) — `wgpu` + `egui` + `mlua` Lua 5.4, 9-crate workspace.
- **Boundary discipline (critical)**:
  - Pass **snapshots and requests**, never pointers to live scene objects.
  - Lua "plans" against owned data; host Rust validates the plan at commit time.
  - Matches `ember-scene`'s existing frame-snapshot / deferred spawn-despawn model.
  - Acceptable cost: `mlua` contains FFI `unsafe`, but it's **confined to one crate**.
- **Chosen variant**: `luajit` (performance) or `lua54` (modern features) via `mlua` feature flags.

---

## 5. `ScriptServer` trait design (L2)

```rust
pub trait ScriptServer {
    fn load_script(&mut self, id: ScriptId, source: &str) -> Result<()>;
    fn reload_script(&mut self, id: ScriptId) -> Result<()>;
    fn call(&mut self, id: ScriptId, fn_name: &str, args: &[Variant]) -> Result<Variant>;
    fn tick(&mut self, snapshot: &FrameSnapshot) -> Result<Vec<ScriptCommand>>;
}
```

- Expose a `game` (or `ember`) namespace in Lua with typed functions: `game.spawn`, `game.get_transform`, `game.emit_signal`, etc.
- **Never** expose raw `NodeTree` references. All commands flow back as `ScriptCommand` values that the host validates and applies.

---

## 6. Runtime architecture: **Hybrid NodeTree + ECS**

### Decision: **Use both** — NodeTree for authoring, ECS for execution.

**Rationale**: This is the modern industry norm (Unity DOTS, Unreal Mass, many recent engines). NodeTree is human-intuitive (editor, hierarchy, parent-child transforms); ECS is machine-optimal (contiguous memory, parallelism — 50–100× CPU gains reported on critical workloads). The debate is over; hybrid is the consensus.

### Chosen integration pattern: **"The Bridge"** (a.k.a. godot-bevy pattern)
Start with this — it's the most explicit and easiest to reason about:

1. **Authoring**: `ember-scene` `NodeTree` is the source of truth. Serialized to `.escene`, edited in `egui` editor.
2. **Play mode**: `NodeTree` projects its nodes into ECS entities (mirror entities with `EntityHandle`, `Transform`, `Name` components).
3. **Simulation**: game systems (physics, Lua scripts, AI) run **on the ECS**.
4. **Sync-back**: ECS-computed transforms are resynchronized to nodes for rendering.
5. **Lua access**: scripts manipulate **ECS entities by ID**, never live nodes. Fully respects the host/script boundary rule.

Alternative patterns noted (not chosen for v1):
- **"Decomposition"** (ByroRedux): NodeTree dissolves entirely into ECS components, tree is a derived view. Cleaner but requires rewriting the editor as an ECS consumer.
- **"Strict separation"**: two independent worlds bridged by handles. Simpler, less unified.

### ECS crate choice
- **`hecs`** is a strong default — lightweight, well-tested, has `hecs-hierarchy` for `Parent`/`Children` with `descendants_depth_first` iterators.
- **`bevy_ecs`** is a viable alternative if you want its scheduler and query ergonomics without the full Bevy engine (as Ymer does).
- **Do not** adopt full Bevy — Ember's identity is being its own engine.

### Synchronization rule (critical)
Minimize round-trips:
- Editor ↔ NodeTree only (outside Play).
- Runtime ↔ ECS only (during Play).
- Bridge activates **only at frame boundaries** — consistent with `ember-scene`'s existing frame-snapshot model.

---

## 7. Things to avoid (anti-patterns)

1. **Do not trust `README.md`** — it describes the abandoned old architecture.
2. **Do not extend `ember-stdlib`** — it's legacy debt tied to `macroquad`. Migrate its contents into proper specialized crates; eventually delete it.
3. **Do not use Rhai** for gameplay scripting (performance collapse). Use Lua via `mlua`.
4. **Do not use Lia** (abandoned, nightly-only).
5. **Do not pass live object pointers across the Lua/Rust boundary** — snapshots only.
6. **Do not sync NodeTree↔ECS every tick** — frame boundaries only.
7. **Do not couple `ember-scene` to any backend** — always go through `ember-servers` traits.
8. **Do not implement UI before the editor foundation is solid** — `ember-ui` is currently a 4-line stub, that's fine; `egui` covers editor needs first.

---

## 8. Migration / roadmap

### Phase 0 — Stabilize current state
- Audit and fix failing tests (~32 currently failing per README) and `cargo clippy -- -D warnings`.
- Freeze `ember-stdlib` additions; mark deprecated.

### Phase 1 — Backend swap
- Build `ember-render-wgpu` and `ember-audio-kira` **in parallel** with existing `macroquad` backends.
- Run the 17 games against both to validate non-regression.
- Switch defaults once stable; archive macroquad crates.

### Phase 2 — Scripting
- Add `ScriptServer` trait to `ember-servers`.
- Implement `ember-scripting-mlua` (choose `luajit` or `lua54`).
- Expose typed `game.*` namespace; enforce snapshot boundary.
- Extend `ember-assets` hot-reload to `.lua` files.

### Phase 3 — Editor
- Rewrite `ember-editor` as `egui` + `wgpu` app.
- Viewport (render to texture → egui panel).
- Hierarchy panel from `NodeTree`.
- Inspector driven by type registry.
- Play/Pause with scene snapshot (temp world).

### Phase 4 — Hybrid runtime
- Introduce `ember-ecs` (hecs or bevy_ecs).
- Implement "The Bridge": NodeTree → ECS projection on Play.
- Sync transforms back at frame boundaries.
- Migrate game systems (physics, AI, scripts) to ECS.

### Phase 5 — Polish
- Type registry to unify editor inspector / RON serialization / Lua bindings.
- Profiling, packaging, WASM build path (already working via `wgpu`).

---

## 9. Reference projects to study

- **Ymer** — Bevy ECS + `wgpu` + `egui` editor; TypeScript→WASM scripting via `wasmtime`. Best reference for editor architecture and component registry.
- **Quasar** (FOSS Hack 2026) — `wgpu` + `egui` + `mlua` Lua 5.4; 9-crate workspace. Proves the exact stack Ember is targeting.
- **godot-bevy** — reference for the NodeTree↔ECS "Bridge" pattern.
- **ByroRedux** — reference for the "Decomposition" pattern (future option).
- **Fyrox** — closest Rust equivalent to Godot's editor-first approach.
- **Bevy** — study ECS ergonomics, asset pipeline 2.0, but do not adopt wholesale.

---

## 10. One-sentence summary

> **Refactor Ember into a Godot-inspired Rust engine with: (a) preserved `ember-servers` trait abstraction, (b) `wgpu` rendering, (c) `kira` audio, (d) Lua scripting via `mlua` with strict snapshot-boundary discipline, (e) `egui` editor rendered in the same `wgpu` pass as the scene, (f) hybrid NodeTree-for-authoring + ECS-for-execution runtime bridged at frame boundaries, and (g) a type registry unifying inspector, serialization, and scripting.**

---

**Reminder for the coding agent**: the vault (`ember-vault/`) is the source of truth for design intent and ADRs. Read it before making architectural changes. Update the README only after the refactor has stabilized.
