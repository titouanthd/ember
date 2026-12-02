//! `make edit GAME=moon-gate`: opens a Moon Gate level in the editor
//! (ADR-039). Another level: `GAME_SCENE=games/moon-gate/scenes/levels/1-02.escene`.

fn main() {
    let config = ember_editor::EditorConfig::from_args(moon_gate::scene::classes());
    let canvas = moon_gate::scene::CANVAS;
    ember_editor::run(config.with_viewport(canvas.x, canvas.y));
}
