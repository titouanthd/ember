# moon-gate

A sliding grid puzzle, Game 18 of the workspace and the first one designed
for the Ember engine rather than ported to it. A paper-lantern spirit slides
across ink-wash courtyards until something stops it; light every lantern to
open the moon gate, then slide through it.

**Status:** round G4 of the v0.2 plan. The pure rules, undo and BFS solver
(G1) run on the engine's nodes (G2). Chapters 1 (Courtyard, 8 levels), 2
(Garden, 9) and 3 (Pond, 8) are `.escene` files made through the editor,
each won in par with F5. Art, animation and sounds are all made in code (G3).
A title screen and a level select keep the best count of every level, its
star (won in par) and the sound switch in `progress.ron` (G4).

```sh
cargo run -p moon-gate          # play: arrows / WASD / swipe, Z undo, R restart, Enter next, M sound, Esc back
make edit GAME=moon-gate        # edit level 1-01
make edit GAME=moon-gate GAME_SCENE=games/moon-gate/scenes/levels/2-01.escene
# a new level from an ASCII board, through the editor's own commands:
cargo run -p moon-gate --example import_level -- 4-01 "Paper Bridge" < board.txt
```

Layout: `scenes/levels/<chapter>-<nn>.escene` (a `Courtyard` root with
`title` and `par`, a `TileMap` board, piece nodes), `scenes/pieces/*.escene`
(piece templates), `scenes/courtyard.etileset` (board colours),
`actions.ron` (input). Code: `src/rules.rs`, `src/solver.rs` (pure),
`src/scene.rs` (nodes), `src/anim.rs` (moves as tweens and cues),
`src/art.rs` (ink-wash textures and strokes), `src/sound.rs` (synthesized
sounds), `src/progress.rs` (saved progress, a persistent node),
`src/menu.rs` (title and level select).

## Rules

| Piece | Char | Rule |
|---|---|---|
| floor | `.` | the spirit slides over it |
| wall | `#` | blocks; so does the board edge |
| spirit | `@` | starts here; every move slides until blocked |
| lantern | `L` | blocks; lights when the spirit is next to it |
| moon gate | `G` | blocks until every lantern is lit; sliding in wins |
| stone | `o` | a slide into it pushes it one floor cell and stops you |
| ink pool | `1`–`9` | entering one sends you out of its twin, same direction |
| paper bridge | `=` | crossed once, then a hole |
| hole | `x` | blocks |

A move that changes nothing is not counted. The fewest moves that win is
the level's par; winning in par earns the star.

## Tests

```sh
cargo test -p moon-gate
```

- `src/*` unit tests: the level parser, the solver, move timelines, the
  painted textures and the synthesized clips.
- `tests/rules.rs`: one scenario per rule, plus undo / restart / par.
- `tests/levels.rs`: every G1 draft level is solvable in exactly its par, and
  each chapter's new piece is needed.
- `tests/level_scenes.rs`: every `.escene` level is solvable in its `par` export.
- `tests/scene.rs`: the game on mocks (`SceneLoop`), all levels played through;
  animation never blocks input; each move plays its sounds.
- `tests/menu.rs`: progress rules and saving, the title → level → level
  select loop, locked levels, mouse and touch, mute.
- `tests/editor.rs`: every scene opens and saves unchanged in the editor, and
  every level is won in par with F5 there.

Design notes live in the vault: `ember-vault/30 Games/Moon Gate/`.
