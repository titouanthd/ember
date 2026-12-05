//! The level scenes (round G2): each `.escene` reads back into the G1
//! board, is solvable in exactly its `par` export, and its pieces are
//! the templates in `scenes/pieces/`.

use ember::prelude::*;
use moon_gate::levels::LEVELS;
use moon_gate::scene::{
    self, BoardError, Courtyard, LEVEL_FILES, PIECE_FILES, Pool, level_text, read_level,
};
use moon_gate::{Game, Level, solve};
use std::path::Path;

fn tree_of(text: &str) -> (NodeTree, NodeId) {
    let mut tree = NodeTree::new();
    let root = PackedScene::from_ron(text)
        .unwrap()
        .instantiate_with(&scene::classes(), scene::pieces(), &mut tree)
        .unwrap();
    tree.set_root(root);
    (tree, root)
}

fn normalized(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn every_level_is_solvable_in_its_par() {
    assert_eq!(LEVEL_FILES.len(), 3);
    for file in LEVEL_FILES {
        let (tree, root) = tree_of(file.text);
        let par = tree.get_as::<Courtyard>(root).unwrap().par;
        let (level, _) = read_level(&tree, root).unwrap_or_else(|e| panic!("{}: {e}", file.id));
        let solution = solve(&level).unwrap_or_else(|| panic!("{} has no solution", file.id));
        assert_eq!(solution.len() as i32, par, "{}: par", file.id);
        let mut game = Game::new(level);
        for dir in solution {
            game.play(dir).unwrap();
        }
        assert!(
            game.is_won() && game.within_par(par as usize),
            "{}",
            file.id
        );
    }
}

#[test]
fn the_files_on_disk_are_the_ones_built_in() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut on_disk: Vec<_> = std::fs::read_dir(crate_dir.join("scenes/levels"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "escene"))
        .collect();
    on_disk.sort();
    let built_in: Vec<_> = LEVEL_FILES.iter().map(|f| crate_dir.join(f.path)).collect();
    assert_eq!(
        on_disk, built_in,
        "every level file is in LEVEL_FILES, in order"
    );
    for f in LEVEL_FILES {
        assert_eq!(
            std::fs::read_to_string(crate_dir.join(f.path)).unwrap(),
            f.text
        );
        assert!(f.path.ends_with(&format!("{}.escene", f.id)));
    }
}

#[test]
fn the_scenes_are_the_g1_draft_boards() {
    for file in LEVEL_FILES {
        let draft = LEVELS.iter().find(|l| l.id == file.id).unwrap();
        let (tree, root) = tree_of(file.text);
        let (text, _) = level_text(&tree, root).unwrap();
        assert_eq!(text, normalized(draft.text), "{}", file.id);
        let courtyard = tree.get_as::<Courtyard>(root).unwrap();
        assert_eq!(courtyard.title, draft.name);
        assert_eq!(courtyard.par as usize, draft.par);
    }
}

#[test]
fn the_board_is_a_tilemap_with_the_courtyard_tiles() {
    let set = scene::tile_set();
    for file in LEVEL_FILES {
        let (tree, root) = tree_of(file.text);
        let board = tree.find(root, "Board").unwrap();
        let map = tree.get_as::<TileMap>(board).unwrap();
        assert_eq!(map.tile_set_path, "courtyard.etileset");
        assert_eq!(map.cell_size, Vec2::splat(48.0));
        let b = map.bounds();
        assert!(b.x >= 0.0 && b.x + b.w <= scene::CANVAS.x, "{}", file.id);
        assert!(
            b.y >= 80.0 && b.y + b.h <= scene::CANVAS.y - 32.0,
            "{}",
            file.id
        );
        for (_, _, symbol) in map.used_cells() {
            assert!(
                set.tile(symbol).is_some(),
                "{}: `{symbol}` has a tile",
                file.id
            );
        }
    }
}

#[test]
fn piece_templates_instantiate_their_class() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    for &(class, path, text) in PIECE_FILES {
        assert_eq!(std::fs::read_to_string(crate_dir.join(path)).unwrap(), text);
        let (tree, root) = tree_of(text);
        assert_eq!(tree.get(root).unwrap().name(), class);
        assert_eq!(tree.children(root).len(), 0, "{class} is one node");
        assert!(scene::classes().is_registered(class), "{class}");
    }
}

/// The levels place their pieces as `instance:` entries (V3.3,
/// ADR-060). Each reads the same board through the pieces built into the
/// game ([`scene::pieces`]), through the files on disk (an
/// `AssetServer` on `scenes/`, as the editor opens them), and in the old
/// class-node form.
#[test]
fn every_level_places_its_pieces_as_instances() {
    let assets =
        ember_assets::AssetServer::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("scenes"))
            .unwrap();
    for file in LEVEL_FILES {
        assert!(file.text.contains("instance: \"pieces/"), "{}", file.id);
        for (class, _, _) in PIECE_FILES {
            assert!(
                !file.text.contains(&format!("class: \"{class}\"")),
                "{}: {class} is an instance",
                file.id
            );
        }
        let (embedded, root) = tree_of(file.text);
        let mut tree = NodeTree::new();
        let from_disk = PackedScene::from_ron(file.text)
            .unwrap()
            .instantiate_with(&scene::classes(), &assets, &mut tree)
            .unwrap();
        tree.set_root(from_disk);
        let class_form = PIECE_FILES
            .iter()
            .fold(file.text.to_string(), |t, (class, path, _)| {
                let inst = format!("instance: \"{}\"", path.trim_start_matches("scenes/"));
                t.replace(&inst, &format!("class: \"{class}\""))
            });
        let (classes, root2) = tree_of(&class_form);
        let board = level_text(&embedded, root).unwrap().0;
        assert_eq!(
            board,
            level_text(&tree, from_disk).unwrap().0,
            "{}",
            file.id
        );
        assert_eq!(board, level_text(&classes, root2).unwrap().0, "{}", file.id);
    }
}

#[test]
fn bad_boards_are_reported() {
    let base = LEVEL_FILES[0].text;
    let read = |text: &str| {
        let (tree, root) = tree_of(text);
        read_level(&tree, root).map(|(l, _)| l)
    };
    // The lantern moved onto the spirit.
    let overlap = base.replace("Vec2(312.0, 208.0)", "Vec2(120.0, 208.0)");
    assert!(matches!(read(&overlap), Err(BoardError::Overlap(_))));
    // The gate moved off the board.
    let off = base.replace("Vec2(312.0, 304.0)", "Vec2(900.0, 304.0)");
    assert_eq!(read(&off).unwrap_err(), BoardError::OffBoard("Gate".into()));
    // No spirit at all: the parser's rule.
    let (mut tree, root) = tree_of(base);
    let spirit = tree.find(root, "Spirit").unwrap();
    tree.remove(spirit);
    assert!(matches!(read_level(&tree, root), Err(BoardError::Parse(_))));
    // A lone pool, and a pool with a bad pair.
    let (mut tree, root) = tree_of(base);
    let pool = tree.insert(Pool {
        position: Vec2::new(168.0, 256.0),
        ..Pool::default()
    });
    tree.attach(pool, root).unwrap();
    assert!(matches!(read_level(&tree, root), Err(BoardError::Parse(_))));
    tree.get_as_mut::<Pool>(pool).unwrap().pair = 12;
    assert!(matches!(
        read_level(&tree, root),
        Err(BoardError::BadPair(_))
    ));
    // Still a valid level once the pool is gone.
    tree.remove(pool);
    let _: Level = read_level(&tree, root).unwrap().0;
}
