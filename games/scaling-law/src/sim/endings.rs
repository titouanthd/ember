//! How a run ends. The final event's choices name an intent
//! (`release`, `shutdown`, `share`, `seized`); the state decides which
//! of the seven endings that intent leads to.

use super::state::Game;

pub const DAWN: &str = "dawn";
pub const WINTER: &str = "winter";
pub const CAGE: &str = "cage";
pub const QUIET: &str = "quiet";
pub const UNPLUGGED: &str = "unplugged";
pub const FRACTURE: &str = "fracture";
pub const SEIZED: &str = "seized";

/// Every ending, in the order the gallery shows them.
pub const ALL: [&str; 7] = [DAWN, WINTER, CAGE, UNPLUGGED, FRACTURE, QUIET, SEIZED];

/// Alignment needed for a released mind to be good for us.
pub const ALIGNED: f64 = 70.0;
/// Below this a released mind is not ours at all.
pub const MISALIGNED: f64 = 45.0;
/// Planet health below which the damage can no longer be undone.
pub const TIPPING_POINT: f64 = 40.0;

pub fn resolve(game: &Game, intent: &str) -> &'static str {
    let a = game.alignment();
    let planet = game.planet;
    match intent {
        "release" => {
            if a >= ALIGNED {
                if planet >= TIPPING_POINT {
                    DAWN
                } else {
                    WINTER
                }
            } else if a >= MISALIGNED {
                CAGE
            } else {
                QUIET
            }
        }
        "shutdown" => {
            // A mind that is far from us and was never given a real
            // off-switch has already left.
            if a < 30.0 && !game.has_flag("off_switch") {
                QUIET
            } else {
                UNPLUGGED
            }
        }
        "share" => {
            if a >= 85.0 && planet >= TIPPING_POINT {
                DAWN
            } else {
                FRACTURE
            }
        }
        "seized" => SEIZED,
        _ => UNPLUGGED,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(alignment_safety: f64, planet: f64) -> Game {
        let mut g = Game {
            generation: 15,
            planet,
            ..Game::default()
        };
        // safety / (safety + risk): pick safety for a given alignment.
        let risk = g.risk();
        g.safety = risk * alignment_safety / (1.0 - alignment_safety);
        g
    }

    #[test]
    fn release_depends_on_alignment_and_planet() {
        assert_eq!(resolve(&game(0.8, 80.0), "release"), DAWN);
        assert_eq!(resolve(&game(0.8, 20.0), "release"), WINTER);
        assert_eq!(resolve(&game(0.55, 80.0), "release"), CAGE);
        assert_eq!(resolve(&game(0.2, 80.0), "release"), QUIET);
    }

    #[test]
    fn shutdown_fails_without_an_off_switch_when_misaligned() {
        assert_eq!(resolve(&game(0.1, 80.0), "shutdown"), QUIET);
        let mut g = game(0.1, 80.0);
        g.set_flag("off_switch");
        assert_eq!(resolve(&g, "shutdown"), UNPLUGGED);
        assert_eq!(resolve(&game(0.6, 80.0), "shutdown"), UNPLUGGED);
    }

    #[test]
    fn sharing_needs_near_perfect_alignment() {
        assert_eq!(resolve(&game(0.9, 80.0), "share"), DAWN);
        assert_eq!(resolve(&game(0.7, 80.0), "share"), FRACTURE);
    }
}
