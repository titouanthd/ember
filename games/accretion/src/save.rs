//! Persistence through `ember_stdlib::storage` (ADR-058).
//!
//! DESIGN §5.5. The `Game` struct is serialized as-is — no separate
//! `Progress`/`RunState` split in V1.2 (that arrives with endgame).
//!
//! Native: `save.ron` in the working directory.
//! Web:    `localStorage["accretion:save"]` (RON string), through the
//!         shared miniquad plugin `crates/ember-stdlib/web/ember_storage.js`.
//!
//! Same key and format as the game's own bridge before V2.4, so existing
//! browser saves still load.

use ember_stdlib::storage::Storage;

use crate::systems::Game;

/// Namespace: the web key prefix (several Ember games share an itch.io
/// origin).
const NAMESPACE: &str = "accretion";

/// The key: `save.ron` on native, `accretion:save` on the web.
const SAVE_KEY: &str = "save";

fn store() -> Storage {
    Storage::new(NAMESPACE)
}

/// Write the game. `true` on success.
pub fn save(game: &Game) -> bool {
    store().save(SAVE_KEY, game)
}

/// Read the saved game, `None` if there is none or it does not parse.
pub fn load() -> Option<Game> {
    store().load(SAVE_KEY)
}

/// Delete the save. `true` if no save is left.
pub fn delete() -> bool {
    store().remove(SAVE_KEY)
}

// ─── Tests (native only) ──────────────────────────────────────

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::components::{BuildingId, Paradigm, ResourceId};
    use crate::prestige;
    use std::sync::Mutex;

    /// Serializes tests that touch the shared `save.ron` file.
    /// `cargo test` runs tests in parallel by default, and all save
    /// tests use the same path — without this, one test's write/delete
    /// clobbers another's mid-flight.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    /// RAII guard: removes `save.ron` on drop (test isolation).
    struct TempSave;
    impl Drop for TempSave {
        fn drop(&mut self) {
            let _ = delete();
        }
    }

    #[test]
    fn save_and_load_roundtrip_empty_game() {
        let _lock = TEST_LOCK.lock().unwrap();
        let _guard = TempSave;
        let _ = delete();

        let game = Game::new();
        assert!(save(&game));
        let loaded = load().expect("save should load back");
        assert_eq!(loaded.paradigm, Paradigm::Dust);
        assert_eq!(loaded.g_total, 0);
        assert_eq!(loaded.g_multiplier, 1.0);
    }

    #[test]
    fn save_and_load_preserves_resources_and_buildings() {
        let _lock = TEST_LOCK.lock().unwrap();
        let _guard = TempSave;
        let _ = delete();

        let mut game = Game::new();
        game.paradigm = Paradigm::Pebbles;
        *game.resources.get_mut(&ResourceId::Dust).unwrap() = 1234.5;
        for _ in 0..3 {
            game.buy_building(BuildingId::DustCollector);
        }
        assert!(save(&game));

        let loaded = load().expect("save should load back");
        assert_eq!(loaded.paradigm, Paradigm::Pebbles);
        assert!(
            (loaded.resources[&ResourceId::Dust] - game.resources[&ResourceId::Dust]).abs() < 1e-6
        );
        assert_eq!(loaded.building_count(BuildingId::DustCollector), 3);
    }

    #[test]
    fn save_and_load_preserves_prestige() {
        let _lock = TEST_LOCK.lock().unwrap();
        let _guard = TempSave;
        let _ = delete();

        let mut game = Game::new();
        game.paradigm = Paradigm::GasGiant;
        *game.resources.get_mut(&ResourceId::Dust).unwrap() = 500_000.0;
        prestige::prestige(&mut game);
        assert!(game.g_total >= 1);

        assert!(save(&game));
        let loaded = load().expect("save should load back");
        assert_eq!(loaded.g_total, game.g_total);
        assert!((loaded.g_multiplier - game.g_multiplier).abs() < 1e-9);
    }

    #[test]
    fn load_returns_none_when_no_file() {
        let _lock = TEST_LOCK.lock().unwrap();
        let _guard = TempSave;
        let _ = delete();
        assert!(load().is_none());
    }

    #[test]
    fn load_returns_none_when_file_is_garbage() {
        let _lock = TEST_LOCK.lock().unwrap();
        let _guard = TempSave;
        assert!(store().set(SAVE_KEY, "not valid ron"));
        assert!(load().is_none());
    }

    #[test]
    fn delete_removes_save() {
        let _lock = TEST_LOCK.lock().unwrap();
        let _guard = TempSave;
        let _ = delete();

        let game = Game::new();
        assert!(save(&game));
        assert!(load().is_some());
        assert!(delete());
        assert!(load().is_none());
    }
}
