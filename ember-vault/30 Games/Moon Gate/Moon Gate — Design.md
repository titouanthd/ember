---
tags: [ember/game, game/moon-gate]
game: Moon Gate
created: "2026-11-27"
---
# Moon Gate — Design

> Status (2026-12-05, round G4): all three chapters are complete, 25 `.escene` levels made through the editor, each won in par with F5. Procedural ink-wash art, animation and sounds, all made in code (G3). A title screen, a level select, stars and saved progress (G4). The web build comes in G5. First draft: [[Next Phase Plan — Engine v0.2 & Game 18#Game 18 — first design draft|v0.2 plan]].

## Pitch

A small paper-lantern spirit crosses ink-wash courtyards at night. **Every move slides** the spirit until something stops it. Light every lantern in the courtyard to open the moon gate. Short handcrafted levels, solved in a few moves, with undo and restart always one key away.

## Core loop

1. Pick a level (chapter map, stars earned so far).
2. Swipe or press a direction: the spirit slides to the next obstacle.
3. Lanterns next to the spirit light; the gate opens when all are lit.
4. Solve in **par** moves for a star; undo and restart freely.
5. Next level; each chapter adds one new piece.

## Rules (as built in G1)

Code: `games/moon-gate/src/rules.rs`. Pure functions over `Level` (static board) and `State` (spirit, lit mask, stones, torn mask, won).

1. **Slide.** A move slides the spirit cell by cell until the next cell blocks: wall, lantern, hole, the board edge, or a closed gate.
2. **Lanterns** light when the spirit is orthogonally next to them: at the start, and on every cell it enters during a slide, not only where it stops. They stay lit.
3. **Gate.** Open once every lantern is lit (a level with none starts open). Sliding into the open gate wins, including in the same slide that lit the last lantern.
4. **Stone.** Sliding into a stone pushes it one cell if that cell is plain floor with no stone; the spirit stops where it is. Otherwise the spirit just stops. Stones never go onto pools, bridges, holes, lanterns or the gate.
5. **Ink pool.** Entering a pool sends the spirit out of its twin; the slide goes on in the same direction. Lanterns next to both pools light. A slide that would loop forever (pools in a cycle, or a pool pair on one open line) is refused (`MoveError::Endless`).
6. **Paper bridge.** Floor that tears into a hole once the spirit leaves it (passing over counts).
7. A move that changes nothing is refused (`MoveError::Blocked`) and not counted. Moves after a win are refused.

Every move returns its events in order (`Step`, `Teleport`, `Push`, `Lit`, `Tore`, `GateOpened`, `Won`) so the view (G2/G3) can animate them. `Game` keeps an undo stack (undo, restart, move count, `within_par`).

### Decisions made in G1

| Question | Choice | Why |
|---|---|---|
| When does a lantern light? | Spirit next to it at any time, mid-slide too | "passing next to" in the draft; one rule covers the start and the stop |
| Does a push move the spirit? | No: the stone moves one cell, the spirit stays | a push is a short, readable beat; pushing again moves the stone again |
| Pools and loops | Detect a repeated (cell, lit, torn) during a slide, refuse the move | lit and torn only grow, so a repeat means a true loop |
| Restart | Clears the undo history | simplest; revisit in G4 if players want undo past a restart |
| Level size limits | ≤ 32 lanterns, ≤ 64 bridges (bit masks) | keeps `State` small and hashable for the solver |

## Pieces (one new per chapter, ≈ 10 levels each)

| Chapter | New piece | Char | Draft levels (G1) |
|---|---|---|---|
| 1 — Courtyard | wall, lantern, gate | `#` `L` `G` | 1-01 First Light (par 3), 1-02 Two Lanterns (5) — shipped |
| 2 — Garden | stone | `o` | 2-01 Heavy Stone (8), 2-02 Rock Garden (8) — shipped |
| 3 — Pond | ink pool | `1`–`9` | 3-01 Ink Pond (4), 3-02 Twin Pools (8) |
| (stretch) 4 — Bridge | paper bridge | `=` (hole `x`) | 4-01 Paper Bridge (5), 4-02 Torn Paths (8) |

### Levels as shipped (G3, G4)

Count per chapter, the plan's 25: **8 + 9 + 8**; the stretch chapter 4 would come on top.

| Chapter | Levels (par) |
|---|---|
| 1 — Courtyard (8) | 1-01 First Light (3), 1-02 Two Lanterns (5), 1-03 Four Wicks (6), 1-04 Night Walk (7), 1-05 Narrow Hall (8), 1-06 Lantern Maze (9), 1-07 Paper Corridor (10), 1-08 Moonlit Court (11) |
| 2 — Garden (9) | 2-01 Heavy Stone (8), 2-02 Rock Garden (8), 2-03 Side Door (8), 2-04 Scholar's Rock (9), 2-05 Raked Gravel (9), 2-06 Mossy Step (10), 2-07 Bamboo Screen (10), 2-08 Two Boulders (11), 2-09 Garden of Stones (13) |
| 3 — Pond (8) | 3-01 Ink Pond (4), 3-02 Twin Pools (8), 3-03 Still Water (7), 3-04 Stepping Ink (8), 3-05 Reed Bank (8), 3-06 Lotus Wells (9), 3-07 Two Moons (9), 3-08 Deep Pond (12) |

New boards came from a random search (solver over random boards of at most 10 × 7 cells, the canvas's limit at 48-unit cells), picked by par and by how many dead ends they hold; in chapter 2 only boards where every stone is needed for par; in chapter 3 only boards where the pools are needed, every pair is used and the solution warps at least twice. `examples/import_level.rs` turns a board into its `.escene` through the editor's `Document` (tile brush, Place, inspector, Save); after that, the `.escene` is the level and the editor is where it changes.

The draft levels are in `src/levels.rs` as ASCII. Six of them were picked from a throwaway random search (solver over random boards, kept only those of par 6–8 where removing the chapter's piece leaves no solution). They are placeholders until chapters are painted in the editor (G3).

## Look, motion and sound (G3)

- **Art: procedural ink-wash** (decided 2026-12-05). Everything is drawn in code, no image files (`src/art.rs`). Textures painted pixel by pixel with seamless noise: the board atlas (paper flagstones, dry-brush ink walls, paper bridge, torn hole), the spirit's 6 idle frames, the lantern flame's 4 flicker frames. Strokes: night sky, stars, moon and cloud, far hills and mist, the board's ink mount, lacquer lanterns with ribs and halo, the moon gate's ring and lattice, grey-wash stones with moss, rippling pools.
- **Motion** (`src/anim.rs`): the rules move at once; the pieces follow a timeline of delayed tweens built from the move's events. A slide eases out, longer for longer slides; a lantern lights as the spirit passes beside it; a push moves the stone where the slide stops; the gate opens; the spirit shrinks into pools and into the gate. A new move, undo or restart finishes the running motion first: input never waits.
- **Sound** (`src/sound.rs`), synthesized as WAVs at start-up: brush swish (slide), stone thud (push), bell per lantern (pentatonic C D E G A by lantern), glide (pool), gong (gate), arpeggio (win). A skipped motion keeps only its gate and win sounds.

### Decisions made in G3

| Question | Choice | Why |
|---|---|---|
| Art (plan open question 2) | Procedural ink-wash, no files | the user's pick; Pagoda's look; sprite sheets are still real textures, painted in code |
| Pieces' sprites: child nodes or owned? | Owned `AnimatedSprite` values, drawn as a placed copy | a child sprite in the piece scene would not follow a piece moved in the editor (no transforms yet, v0.3 A1) |
| View state | Exports stay the rules' state; view-only fields (`offset`, `scale`, `dark`, `flare`, `opening`) rest at zero | tests and the editor read `position` / `lit` / `open` as before |
| Skipped motion | Snap to the end; play only gate and win | rapid input would stack steps and bells |
| Chapter sizes | 8 + 9 + 8 | 25 in all; chapter 1 has fewer distinct ideas than stones allow |

## Menus and progress (G4)

- **Title** (`src/menu.rs`, built in code): the open moon gate with the idle spirit; Play (Continue once a level is solved: the next level to play), Levels, Sound on/off, Quit; star and solved counts.
- **Level select**: a row of tiles per chapter; locked, open, solved, starred; the selected level's name, par and best. Arrows or swipes, Enter, click or tap; Escape to the title.
- **Progress** (`src/progress.rs`): a persistent node (ADR-059) that saves the best count per level and the sound switch through `ember_stdlib::storage`, and owns the textures and sounds.

### Decisions made in G4

| Question | Choice | Why |
|---|---|---|
| Star | Won in par or fewer moves; the best count is kept | par is the solver's optimum, so a star is a perfect solve |
| Unlocking | A level opens when one of the two before it is solved | one stuck level never blocks the game, the order still guides |
| Escape | Level → level select → title → quit | Escape quitting from a level lost the player's place |
| After the last level | The level select, not 1-01 | the end of the game is a place to see the stars |
| Save | `ember_stdlib::storage` (RON natively, `localStorage` on the web), saved on every change | the V2.4 brick; the draft's `Persistence<T>` is native-only |
| Menus | Built in code, not `.escene` | they hold no layout an editor would change; the levels are the editor's work |
| Music | None yet | not in a round; the sounds carry the mood |

## Engine bricks used

Planned, by round: `TileMap` for floor and walls (V2.1 → G2 ✅), instanced piece scenes for lantern, stone and pool (V3.3 ✅), `AnimatedSprite` for the spirit and flames and `Tween` for slides (V2.3 → G3), the input action map for keys + swipe (V1.3), `change_scene` for menu ↔ level (V2.2 → G4 ✅), a persistent `Progress` node (V2.5 → G4 ✅) saving through `ember_stdlib::storage` (V2.4) for stars, `AudioServer` + `music`, `fx` for the light-up burst, `ember-ui` for menus, virtual resolution (ADR-041) for the web/mobile shell. G1 uses only `ember_stdlib::Grid` for the board.

## Data files (.ron)

- G1: levels are ASCII strings in `src/levels.rs` (`LevelDef { id, name, par, text }`); `Level::parse` reads them.
- G2: `scenes/levels/<chapter>-<nn>.escene`, one per level (1-01, 1-02, 2-01 so far), with `par` and `title` as exports on the `Courtyard` root. The board is a `TileMap` whose symbols are the ASCII legend's terrain (`#` `.` `=` `x`); pieces are nodes at their cell's `position`. `scene::read_level` rebuilds the ASCII board from a scene, so the legend stays the test format. `scenes/pieces/*.escene` are the piece scenes; since V3.3 (ADR-060) levels place them as `instance:` entries, resolved in the game from the embedded copies (`scene::pieces()`, a `SceneSet`) and in the editor from `scenes/` (Scenes tab → Place, snapped to the board's cells). `scenes/courtyard.etileset` holds the board colours and `actions.ron` the input.
- No `assets/`: the atlas, sprite frames and sounds are made in code (G3).

## Tests

- `src/level.rs`: parser (every piece, edges, bad input).
- `src/solver.rs`: shortest solution, unsolvable level, state limit.
- `tests/rules.rs`: one scenario per rule, events, undo / restart / par.
- `tests/levels.rs`: **every level is solvable in exactly its par** (BFS) and the solution replays through `Game`; each chapter's new piece is needed (removing it leaves no solution in par); ids unique and in order.
- `tests/level_scenes.rs` (G2): every `.escene` level is solvable in exactly its `par` export; boards match the G1 drafts; piece templates; every level places its pieces as `instance:` entries and reads the same board embedded, from disk and in class form (V3.3). G3: chapters 1 (8) and 2 (9) complete, titles unique, chapter 2 needs its stones, par climbs through a chapter. G4: chapter 3 (8) complete and needs its pools.
- `tests/scene.rs` (G2): `SceneLoop` on mocks, keys → slide / light / push / undo / restart, every level played to a win and on to the next via scene change. G3: the kit is made once, a move animates then rests, animation never blocks input, a pushed stone slides, moves play their sounds, every level is won in par with its sounds. G4: Escape goes to the level select, the last level leads to it.
- `tests/menu.rs` (G4): progress rules (open, solved, star, next to play), save and load, the title → level → level select loop on one persistent `Progress`, locked levels, pointer input, mute.
- `src/anim.rs`, `src/art.rs`, `src/sound.rs` (G3): timeline timing, seamless noise and sheets, clips and the WAV header.
- `tests/editor.rs` (G2): every level and piece opens and saves byte-for-byte; a moved lantern saves, reloads and changes the board; the preview draws it. V3.1–V3.3: painting, Play / Stop, placing a stone. G3: every level opened as `make edit` does is won in par with F5, Enter goes to the next level, Stop leaves the file byte-identical.

## Open questions

- ~~**Art** (plan open question 2)~~: procedural ink-wash, decided 2026-12-05.
- **Mobile** (plan open question 4): swipe only, or on-screen arrows too?
- Should stones be pushable onto paper bridges (and tear them, or fall into holes and fill them)? Not in G1; a chapter-4 idea if it needs more depth.
- Par from the solver vs. a hand-set par: today par = the BFS optimum, checked by the test. Keep that, or allow a looser par for early levels?
