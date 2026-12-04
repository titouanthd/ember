//! Writes real save files at chosen points of a run, for the itch.io
//! screenshots (`tools/itch-media/capture-screenshots.mjs`).
//!
//! The careful bot plays one run headless; each stage is saved the first
//! time its condition holds, as `<out>/<stage>.ron`, in the exact RON the
//! game writes to `localStorage["scaling-law:run"]`.
//!
//! Usage: cargo run -p scaling-law --example stage_saves -- <out-dir>

use ember_stdlib::storage::Storage;
use scaling_law::sim::Game;
use scaling_law::sim::bot::{Bot, Style};

/// Name and condition of each stage, in the order they happen.
type Stage = (&'static str, fn(&Game) -> bool);

const STAGES: [Stage; 5] = [
    // Era I: the first models train while the garage grows.
    ("early", |g| {
        g.generation >= 2 && g.training.is_some() && g.pending.is_none()
    }),
    // Era III: products, a lab, a mind with many layers.
    ("mid", |g| {
        g.generation >= 7 && g.training.is_some() && g.pending.is_none()
    }),
    // A story card waiting for a choice, mid-game.
    ("card", |g| {
        g.generation >= 9
            && g.pending
                .as_deref()
                .is_some_and(|id| id != "final" && id != "seized")
    }),
    // Era V: the planetary mind.
    ("late", |g| {
        g.generation >= 13 && g.training.is_some() && g.pending.is_none()
    }),
    // The last choice; the capture answers it to reach an ending.
    ("final", |g| g.pending.as_deref() == Some("final")),
];

fn main() {
    let out = std::env::args()
        .nth(1)
        .expect("usage: stage_saves <out-dir>");
    std::fs::create_dir_all(&out).expect("create the output folder");
    let storage = Storage::in_dir("scaling-law", &out);

    let mut bot = Bot::new(Style::Careful);
    let mut game = Game::default();
    let mut next = 0;
    while next < STAGES.len() && game.ending.is_none() && game.time < 3.0 * 3600.0 {
        bot.play(&mut game, 0.25);
        game.cues.clear();
        let (name, reached) = STAGES[next];
        if reached(&game) {
            assert!(storage.save(name, &game), "could not save {name}");
            println!(
                "  ✓ {name:<6} gen {:2} at {:.0} s",
                game.generation, game.time
            );
            next += 1;
        }
    }
    assert_eq!(
        next,
        STAGES.len(),
        "the run ended before every stage was reached"
    );
}
