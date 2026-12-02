//! Moon Gate on mocks (`SceneLoop`, ADR-052 actions, ADR-054 scene
//! change): keys move the spirit, the pieces follow the rules, and
//! passing the gate leads to the next level.

use ember::prelude::*;
use ember_servers::{MockAudio, MockRenderer, RecordedCall};
use moon_gate::Dir;
use moon_gate::scene::{self, Courtyard, Gate, LEVEL_FILES, Lantern, Spirit, Stone};

type Game = SceneLoop<MockRenderer, MockAudio>;

fn game(index: usize) -> Game {
    let mut g = SceneLoop::new(
        scene::level_tree(index).unwrap(),
        MockRenderer::new(),
        MockAudio::new(),
        Rect::new(0.0, 0.0, scene::CANVAS.x, scene::CANVAS.y),
    )
    .with_class_db(scene::classes())
    .with_action_map(scene::action_map());
    assert!(g.init());
    g
}

/// One frame with `key` pressed, then one with nothing (a fresh edge).
fn press(g: &mut Game, key: Key) {
    g.set_input(Input {
        keys_pressed: vec![key],
        keys_down: vec![key],
        ..Default::default()
    });
    g.process(1.0 / 60.0);
    g.set_input(Input::default());
    g.process(1.0 / 60.0);
}

fn key(dir: Dir) -> Key {
    match dir {
        Dir::Up => Key::Up,
        Dir::Down => Key::Down,
        Dir::Left => Key::Left,
        Dir::Right => Key::Right,
    }
}

fn courtyard(g: &Game) -> &Courtyard {
    g.tree.get_as::<Courtyard>(g.tree.root().unwrap()).unwrap()
}

fn node<'a, T: Node>(g: &'a Game, name: &str) -> &'a T {
    let root = g.tree.root().unwrap();
    g.tree
        .get_as::<T>(g.tree.find(root, name).unwrap())
        .unwrap()
}

fn solve(g: &Game) -> Vec<Dir> {
    moon_gate::solve(courtyard(g).game.as_ref().unwrap().level()).unwrap()
}

#[test]
fn ready_reads_the_level_and_places_the_pieces() {
    let g = game(0);
    let c = courtyard(&g);
    assert_eq!(
        (c.id(), c.title.as_str(), c.par),
        ("1-01", "First Light", 3)
    );
    assert!(c.error.is_none());
    assert_eq!(c.game.as_ref().unwrap().moves(), 0);
    assert_eq!(
        node::<Spirit>(&g, "Spirit").position,
        Vec2::new(120.0, 208.0)
    );
    assert!(!node::<Lantern>(&g, "Lantern").lit);
    assert!(!node::<Gate>(&g, "Gate").open);
}

#[test]
fn a_key_slides_the_spirit_and_lights_the_lantern() {
    let mut g = game(0);
    press(&mut g, Key::Right);
    // Slides to the cell left of the lantern, which lights; the gate opens.
    assert_eq!(
        node::<Spirit>(&g, "Spirit").position,
        Vec2::new(264.0, 208.0)
    );
    assert!(node::<Lantern>(&g, "Lantern").lit);
    assert!(node::<Gate>(&g, "Gate").open);
    assert_eq!(courtyard(&g).game.as_ref().unwrap().moves(), 1);
    // A blocked move is not counted; WASD works too.
    press(&mut g, Key::D);
    assert_eq!(courtyard(&g).game.as_ref().unwrap().moves(), 1);
    // Undo and restart put the pieces back.
    press(&mut g, Key::Z);
    assert_eq!(
        node::<Spirit>(&g, "Spirit").position,
        Vec2::new(120.0, 208.0)
    );
    assert!(!node::<Lantern>(&g, "Lantern").lit);
    press(&mut g, Key::Down);
    press(&mut g, Key::R);
    assert_eq!(
        node::<Spirit>(&g, "Spirit").position,
        Vec2::new(120.0, 208.0)
    );
    assert_eq!(courtyard(&g).game.as_ref().unwrap().moves(), 0);
}

#[test]
fn a_push_moves_the_stone_node() {
    let mut g = game(2);
    let before: Vec<Vec2> = ["Stone1", "Stone2"]
        .iter()
        .map(|n| node::<Stone>(&g, n).position)
        .collect();
    press(&mut g, Key::Up); // the spirit pushes the stone above it
    let after: Vec<Vec2> = ["Stone1", "Stone2"]
        .iter()
        .map(|n| node::<Stone>(&g, n).position)
        .collect();
    assert_ne!(before, after);
    assert!(after.contains(&Vec2::new(96.0, 256.0)), "{after:?}");
}

#[test]
fn every_level_plays_through_to_the_next() {
    let mut g = game(0);
    for (i, file) in LEVEL_FILES.iter().enumerate() {
        assert_eq!(courtyard(&g).id(), file.id);
        for dir in solve(&g) {
            assert!(!courtyard(&g).game.as_ref().unwrap().is_won());
            press(&mut g, key(dir));
        }
        let c = courtyard(&g);
        let played = c.game.as_ref().unwrap();
        assert!(
            played.is_won() && played.within_par(c.par as usize),
            "{}",
            file.id
        );
        // Moves after the win do nothing; Enter changes the scene.
        press(&mut g, Key::Left);
        assert_eq!(courtyard(&g).id(), file.id);
        press(&mut g, Key::Enter);
        assert!(g.take_scene_error().is_none());
        let next = LEVEL_FILES[(i + 1) % LEVEL_FILES.len()].id;
        assert_eq!(courtyard(&g).id(), next);
        assert_eq!(courtyard(&g).game.as_ref().unwrap().moves(), 0);
    }
}

#[test]
fn the_board_and_hud_draw() {
    let mut g = game(0);
    g.rendering_mut().clear_calls();
    g.draw();
    let calls = g.rendering().calls();
    let rects = calls
        .iter()
        .filter(|c| matches!(c, RecordedCall::DrawRect { .. }))
        .count();
    assert!(rects >= 7 * 5, "one rect per board cell, got {rects}");
    let texts: Vec<String> = calls
        .iter()
        .filter_map(|c| match c {
            RecordedCall::DrawText { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(texts.iter().any(|t| t.contains("First Light")), "{texts:?}");
    assert!(texts.iter().any(|t| t == "moves 0 / par 3"), "{texts:?}");
}

#[test]
fn escape_quits() {
    let mut g = game(1);
    press(&mut g, Key::Escape);
    assert!(g.tree.quit_requested());
}
