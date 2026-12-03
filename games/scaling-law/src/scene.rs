//! Scaling Law as a node tree: one root, `Lab`. Each `process` lays the
//! UI out and answers input (`App::update`); `draw` replays it scaled to
//! the window. Sound is synthesised in `ready`; saves go through
//! `ember_stdlib::storage`.

use ember::prelude::*;
use ember_stdlib::storage::Storage;

use crate::app::{App, Meta};
use crate::audio::Audio;
use crate::save;
use crate::sim::Game;
use crate::ui::draw::{DESIGN, View};

const FONT: &[u8] = include_bytes!("../assets/fonts/DejaVuSansMono.ttf");

pub struct Lab {
    name: String,
    pub app: App,
    storage: Option<Storage>,
    audio: Option<Audio>,
    view: View,
}

impl Lab {
    /// `storage: None` keeps everything in memory (tests).
    pub fn new(saved: Option<Game>, meta: Meta, storage: Option<Storage>) -> Self {
        Self {
            name: "Lab".into(),
            app: App::new(saved, meta),
            storage,
            audio: None,
            view: View::fit(DESIGN),
        }
    }
}

impl Object for Lab {
    fn class_name() -> &'static str {
        "Lab"
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl NodeName for Lab {
    fn name(&self) -> &str {
        &self.name
    }
    fn set_name(&mut self, name: String) {
        self.name = name;
    }
}

impl Node for Lab {
    fn ready(&mut self, ctx: &mut NodeContext) {
        if let Ok(font) = ctx.render().create_font(FONT) {
            ctx.render().set_default_font(Some(font));
        }
        let mut audio = Audio::load(ctx.audio());
        audio.muted = self.app.meta.muted;
        self.audio = Some(audio);
    }

    fn process(&mut self, dt: f32, ctx: &mut NodeContext) {
        let vp = ctx.viewport();
        self.view = View::fit(vp.size());
        let input = ctx.input().clone();
        let dt = dt.min(0.25);
        let out = self.app.update(&input, &self.view, dt);

        if let Some(audio) = &mut self.audio {
            audio.muted = self.app.meta.muted;
            for s in &out.sfx {
                audio.play(ctx.audio(), *s);
            }
            let era = match self.app.screen {
                crate::app::Screen::Game => Some(self.app.game.era()),
                crate::app::Screen::Title => Some(0),
                crate::app::Screen::Ending => None,
            };
            audio.ambience(ctx.audio(), era);
        }
        if let Some(s) = &self.storage {
            if out.save_run && self.app.has_save {
                save::save_run(s, &self.app.game);
            }
            if out.delete_run {
                save::delete_run(s);
            }
            if out.save_meta {
                save::save_meta(s, &self.app.meta);
            }
        }
        if out.quit {
            ctx.quit();
        }
    }

    fn draw(&self, ctx: &mut DrawContext) {
        self.app.draw(ctx.render(), &self.view);
    }
}

pub fn build_tree(saved: Option<Game>, meta: Meta, storage: Option<Storage>) -> NodeTree {
    NodeTree::with_root(Lab::new(saved, meta, storage))
}

pub fn run() {
    let storage = save::storage();
    let saved = save::load_run(&storage);
    let meta = save::load_meta(&storage);
    let game = SceneLoop::new(
        build_tree(saved, meta, Some(storage)),
        MacroquadRenderer::new(),
        MacroquadAudio::new(),
        Rect::new(0.0, 0.0, DESIGN.x, DESIGN.y),
    )
    .with_viewport_following_window();
    run_window_with(
        WindowConfig::new("Scaling Law", DESIGN.x as i32, DESIGN.y as i32).high_dpi(true),
        game,
    );
}
