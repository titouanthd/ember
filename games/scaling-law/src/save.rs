//! Saves through `ember_stdlib::storage` (ADR-058): the run under
//! `run`, endings and settings under `meta`. Native: files in
//! `~/.scaling-law/`; web: `localStorage["scaling-law:<key>"]`.

use ember_stdlib::storage::Storage;

use crate::app::Meta;
use crate::sim::Game;

const NAMESPACE: &str = "scaling-law";
const RUN: &str = "run";
const META: &str = "meta";

pub fn storage() -> Storage {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
            return Storage::in_dir(
                NAMESPACE,
                std::path::PathBuf::from(home).join(".scaling-law"),
            );
        }
    }
    Storage::new(NAMESPACE)
}

pub fn load_run(s: &Storage) -> Option<Game> {
    let mut g: Game = s.load(RUN)?;
    g.normalize();
    Some(g)
}

pub fn save_run(s: &Storage, g: &Game) -> bool {
    s.save(RUN, g)
}

pub fn delete_run(s: &Storage) -> bool {
    s.remove(RUN)
}

pub fn load_meta(s: &Storage) -> Meta {
    s.load(META).unwrap_or_default()
}

pub fn save_meta(s: &Storage, m: &Meta) -> bool {
    s.save(META, m)
}
