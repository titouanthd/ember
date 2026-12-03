# bore-inc

**Status: abandoned prototype** — playable mining/truck/HQ loop, 228 tests,
native + WASM, running on the Ember engine as a node tree. Robots, map/intro screens, and the level-complete objective
were never finished. See **Status** below.

An incremental mining game. Archie the cat drills a tunnel through a
mountain with robot employees, so the Bore Inc. truck can cross.

Inspired by *Sandustry* (rendering), *Motherload* (mining economy),
*Cookie Clicker* / *Adventure Capitalist* (incremental loop),
*SteamWorld Dig* (digging), *Factorio* (automation), *Overcooked*
(top-down map).

**Restriction**: movement input only. No menus, no clicking, no mouse.
See `ember-vault/30 Games/Bore Inc/Bore Inc — Design.md` §2.

## Running

### Native

```sh
cargo run --release -p bore-inc
```

### Web (WASM)

```sh
./tools/build-web.sh
cd dist/web && python3 -m http.server 8080
# → http://localhost:8080
```

## Controls

Movement only.

| Input | Action |
|---|---|
| Left / Right | Move Archie |
| Space | Jump |
| Push against a solid | Mine it (hold to keep mining) |
| Push against a button / door | Activate (deposit bag, enter truck) |
| Left / Right inside the truck | Drive |
| Jump on an upgrade block | Buy it |

Any movement key starts the game from the title screen.

## Assets

`assets/DejaVuSansMono.ttf` and `assets/archie.png` are built into the
binary (`include_bytes!`), so native and web load them the same way and
the web bundle needs no `assets/` folder. Music tracks, once the
playlist has any, are read from `assets/` natively.

## Structure

See `ember-vault/30 Games/Bore Inc/Bore Inc — Design.md` for the design intent; the code has grown well beyond the
Session 2 starter kit.

```
src/
  main.rs        — 5 lines: scene::run()
  scene.rs       — the BoreInc root node: builds the app in ready, runs it
  lib.rs         — module list + reexports
  paths.rs       — runtime asset / progress path resolution
  config.rs      — GameContext, palette
  components.rs  — TileKind, ResourceKind, Tile
  systems.rs     — AppState + Game (app shell + world simulation)
  world.rs       — tile grid, collision, mining, delta persistence
  levelgen.rs    — procedural mountain generation
  player.rs      — Archie movement, mining, jump
  bag.rs         — bag capacity + deposits
  truck.rs       — drivable truck, storage, tunnel constraints
  drop.rs        — resource drops
  hq.rs          — HQ / upgrade blocks / cargo
  upgrade.rs     — upgrade definitions + effects
  hud.rs         — in-game HUD
  input.rs       — movement-only input mapping
  atlas.rs       — procedural RGBA atlas
  pixel.rs       — pixel-perfect camera/sprite helpers
  background.rs  — parallax backdrop
  sprites/       — procedural Archie / truck sprite generators
  audio.rs       — MusicPlayer (native + wasm)
  progress.rs    — save / load (RON native, localStorage wasm)
  rng.rs         — deterministic level seeds
  fonts.rs       — font loading
```

## Status

**Playable prototype, abandoned as a jam project.** Implemented: mining by
movement, resource drops, bag capacity, the drivable truck and its storage,
HQ selling and upgrades, procedural levels with deterministic seeds, delta
persistence, pixel-perfect sprites, and a web/WASM build. 228 tests pass
(201 unit + 21 integration + 6 headless scene tests).

**Incomplete:** robot employees (only capsule tiles and unlock flags exist),
the map screen (`MAP` is a placeholder), the intro screen (`INTRO` is a
placeholder), and the full level-completion loop. The design doc's "get the
truck to the finish line" objective is not yet a win condition.

The game still compiles for wasm and remains a useful second reference port
(see `ember-vault/20 Workspace/Browser Build (WASM).md`), so do not delete it while it is a workspace member
— but expect it to break first on engine or glam bumps.

## Documentation

Design notes, session logs and release notes live in the Obsidian vault: `ember-vault/30 Games/Bore Inc/` (hub note: `Bore Inc.md`).
