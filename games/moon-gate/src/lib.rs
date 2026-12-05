//! Moon Gate — a sliding grid puzzle (Game 18).
//!
//! A paper-lantern spirit slides across ink-wash courtyards until something
//! stops it. Light every lantern to open the moon gate, then slide into it.
//!
//! The rules are pure (round G1); [`scene`] runs them on the engine's
//! nodes (round G2), drawn, animated and voiced in code (round G3), behind
//! a title screen and a level select that remember progress (round G4).
//! - [`level`]: the static board and its ASCII text form.
//! - [`rules`]: one move, the state it produces, and an undo history.
//! - [`solver`]: breadth-first search for the shortest solution (the par).
//! - [`levels`]: draft levels, each proven solvable in par by the tests.
//! - [`scene`]: the node classes, the level scenes and the game loop.
//! - [`anim`]: a move's events as tweens and sound cues.
//! - [`art`]: the ink-wash look, textures and strokes made in code.
//! - [`sound`]: the sounds, synthesized in code.
//! - [`progress`]: best counts, stars, open levels, saved (round G4).
//! - [`menu`]: the title screen and the level select (round G4).

pub mod anim;
pub mod art;
pub mod level;
pub mod levels;
pub mod menu;
pub mod progress;
pub mod rules;
pub mod scene;
pub mod solver;
pub mod sound;

pub use level::{Cell, Level, ParseError, Tile};
pub use rules::{Dir, Event, Game, MoveError, State, apply};
pub use solver::{DEFAULT_STATE_LIMIT, solve, solve_within};
