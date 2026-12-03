//! `make edit GAME=moon-gate`, headless: every level opens in
//! `ember_editor::Document`, saves without changing a byte, and an edit
//! saves, reloads and changes the board the game reads (ADR-039).

use ember::prelude::*;
use ember_editor::{Document, EditorConfig};
use moon_gate::scene::{self, Courtyard, LEVEL_FILES, Lantern, PIECE_FILES, read_level};
use std::path::PathBuf;

/// A scratch copy of a level, one per test.
fn scratch(test: &str, index: usize) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("moon-gate-editor-{}-{test}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = &LEVEL_FILES[index];
    let path = dir.join(format!("{}.escene", file.id));
    std::fs::write(&path, file.text).unwrap();
    path
}

#[test]
fn every_level_opens_and_saves_unchanged() {
    for (i, file) in LEVEL_FILES.iter().enumerate() {
        let path = scratch("lossless", i);
        let mut doc = Document::open(&path, scene::classes()).unwrap();
        let rows: Vec<_> = doc
            .outline()
            .iter()
            .map(|r| (r.depth, r.name.clone()))
            .collect();
        assert_eq!(rows[0], (0, "Courtyard".to_string()), "{}", file.id);
        assert_eq!(rows[1], (1, "Board".to_string()), "{}", file.id);
        assert!(rows.iter().any(|r| r.1 == "Spirit"), "{}", file.id);
        doc.save().unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            file.text,
            "{}",
            file.id
        );
    }
}

#[test]
fn every_piece_template_opens_and_saves_unchanged() {
    let dir = std::env::temp_dir().join(format!("moon-gate-editor-{}-pieces", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for &(class, _, text) in PIECE_FILES {
        let path = dir.join(format!("{class}.escene"));
        std::fs::write(&path, text).unwrap();
        let mut doc = Document::open(&path, scene::classes()).unwrap();
        assert!(doc.property_text(doc.root(), "position").is_ok(), "{class}");
        doc.save().unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text, "{class}");
    }
}

#[test]
fn par_and_title_are_editable_exports() {
    let doc = Document::open(scratch("exports", 0), scene::classes()).unwrap();
    let root = doc.root();
    assert_eq!(doc.property_text(root, "par").unwrap(), "3");
    assert!(doc.property_text(root, "title").is_ok());
    let lantern = doc.find("Lantern").unwrap();
    assert_eq!(
        doc.property_text(lantern, "position").unwrap(),
        "312.0, 208.0"
    );
}

#[test]
fn moving_a_lantern_saves_reloads_and_changes_the_board() {
    let path = scratch("edit", 0);
    let mut doc = Document::open(&path, scene::classes()).unwrap();
    let lantern = doc.find("Lantern").unwrap();
    // One cell down: (5, 1) -> (5, 2).
    doc.set_property_text(lantern, "position", "312, 256")
        .unwrap();
    doc.set_property_text(doc.root(), "par", "4").unwrap();
    assert!(doc.is_dirty());
    doc.save().unwrap();

    let reopened = Document::open(&path, scene::classes()).unwrap();
    let (level, _) = read_level(reopened.tree(), reopened.root()).unwrap();
    assert_eq!(level.lanterns(), &[(5, 2)]);
    let par = reopened
        .tree()
        .get_as::<Courtyard>(reopened.root())
        .unwrap()
        .par;
    assert_eq!(par, 4);
    assert!(moon_gate::solve(&level).is_some(), "still solvable");
}

#[test]
fn painting_the_board_saves_and_changes_the_level() {
    let path = scratch("paint", 0);
    // The level names `courtyard.etileset`; the editor finds it next to
    // the scene (or above), as in `scenes/`.
    std::fs::write(path.with_file_name("courtyard.etileset"), scene::TILES).unwrap();
    let mut doc = Document::open(&path, scene::classes()).unwrap();
    let board = doc.find("Board").unwrap();
    let set = doc
        .tile_map(board)
        .unwrap()
        .tile_set()
        .expect("tile set found");
    assert!(set.tile('#').is_some() && set.tile('.').is_some());
    // 1-01: a wall in the middle of the courtyard, at cell (3, 2).
    assert!(doc.paint(board, &[(3, 2)], Some('#')).unwrap());
    assert_eq!(
        doc.paint(board, &[(3, 3)], Some('L')),
        Err(ember_editor::EditorError::UnknownTile('L')),
        "pieces are nodes, not tiles"
    );
    doc.save().unwrap();

    let reopened = Document::open(&path, scene::classes()).unwrap();
    let (level, _) = read_level(reopened.tree(), reopened.root()).unwrap();
    assert_eq!(level.tile((3, 2)), Some(moon_gate::Tile::Wall));
    assert_eq!(level.tile((2, 2)), Some(moon_gate::Tile::Floor));
}

#[test]
fn the_edit_example_parses_its_arguments() {
    let c = EditorConfig::parse(scene::classes(), ["scenes/levels/1-01.escene"]).unwrap();
    assert_eq!(c.scene, PathBuf::from("scenes/levels/1-01.escene"));
    let c = c.with_viewport(scene::CANVAS.x, scene::CANVAS.y);
    assert_eq!(c.viewport, Some(scene::CANVAS));
}

/// The editor window: `ready` runs on the document, so the board gets
/// its tile set and the pieces their state, and the preview draws them.
mod window {
    use super::*;
    use ember_editor::app::{EditorApp, EditorLayout, build_app_tree, preview_camera};
    use ember_servers::{MockAudio, MockRenderer, RecordedCall};

    #[test]
    fn the_preview_draws_the_board_and_pieces() {
        let doc = Document::open(scratch("preview", 1), scene::classes()).unwrap();
        let app = EditorApp::new(doc).with_viewport(Some(scene::CANVAS));
        let mut e = SceneLoop::new(
            build_app_tree(app),
            MockRenderer::new(),
            MockAudio::new(),
            Rect::new(0.0, 0.0, 1100.0, 700.0),
        );
        assert!(e.init());
        let root = e.tree.root().unwrap();
        let app = e.tree.get_as::<EditorApp>(root).unwrap();
        assert!(!app.doc.is_dirty(), "ready does not dirty the level");
        let c = app.doc.tree().get_as::<Courtyard>(app.doc.root()).unwrap();
        assert!(c.error.is_none() && c.game.is_some());
        let lantern = app.doc.find("Lantern1").unwrap();
        assert!(app.doc.tree().get_as::<Lantern>(lantern).is_some());

        e.rendering_mut().clear_calls();
        e.draw();
        let preview = preview_camera(Some(scene::CANVAS), &EditorLayout::default());
        let mut inside = false;
        let mut cells = Vec::new();
        let mut ellipses = 0;
        for call in e.rendering().calls() {
            match call {
                RecordedCall::SetCamera(cam) => inside = *cam == preview,
                RecordedCall::DrawRect { rect, .. } if inside => cells.push(*rect),
                RecordedCall::DrawEllipse { .. } if inside => ellipses += 1,
                _ => {}
            }
        }
        // Board 1-02 is 8x7 cells at (48, 112).
        assert!(
            cells.contains(&Rect::new(48.0, 112.0, 48.0, 48.0)),
            "{cells:?}"
        );
        assert!(cells.contains(&Rect::new(384.0, 400.0, 48.0, 48.0)));
        assert!(ellipses >= 2, "two lanterns");
    }
}
