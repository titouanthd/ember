//! The app: title screen, the game, story cards, era title cards and
//! endings. `update` runs once per frame in `process`: it lays out the
//! screen in design space, answers input, and leaves draw commands in
//! `ui` for `draw` to replay.

use ember::prelude::*;
use serde::{Deserialize, Serialize};

use crate::audio::Sfx;
use crate::format as f;
use crate::sim::content;
use crate::sim::endings;
use crate::sim::story::{self, Effects};
use crate::sim::{Cue, Game, Shop};
use crate::ui::draw::{Pointer, Ui, View, mix, rect, text_width};
use crate::ui::fx::Fx;
use crate::ui::hud::{self, Ctx, Panels};
use crate::ui::{mind, theme};

/// What survives between runs: endings seen, sound setting.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Meta {
    pub endings: Vec<String>,
    pub muted: bool,
    pub runs: u32,
    pub best_time: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Screen {
    Title,
    Game,
    Ending,
}

/// What the scene should do after a frame.
#[derive(Debug, Default)]
pub struct Out {
    pub sfx: Vec<Sfx>,
    pub save_run: bool,
    pub save_meta: bool,
    pub delete_run: bool,
    pub quit: bool,
}

pub struct App {
    pub game: Game,
    pub meta: Meta,
    pub screen: Screen,
    pub has_save: bool,
    pub ui: Ui,
    pub fx: Fx,
    panels: Panels,
    /// Era title card on screen, and how long it has been up.
    era_card: Option<(usize, f32)>,
    /// Seconds the current story card has been open.
    event_t: f32,
    ending_t: f32,
    time: f32,
    autosave: f32,
    title_demo: Game,
    confirm_new: bool,
    shake: Vec2,
}

impl App {
    pub fn new(saved: Option<Game>, meta: Meta) -> Self {
        let has_save = saved
            .as_ref()
            .is_some_and(|g| g.ending.is_none() && g.time > 1.0);
        let mut title_demo = Game {
            generation: 7,
            ..Game::default()
        };
        title_demo.safety = title_demo.risk() * 3.0;
        title_demo.training = Some(crate::sim::state::Training {
            model: 7,
            progress: 0.0,
            needed: 1.0,
        });
        Self {
            game: saved.filter(|_| has_save).unwrap_or_default(),
            meta,
            screen: Screen::Title,
            has_save,
            ui: Ui::default(),
            fx: Fx::default(),
            panels: Panels::default(),
            era_card: None,
            event_t: 0.0,
            ending_t: 0.0,
            time: 0.0,
            autosave: 0.0,
            title_demo,
            confirm_new: false,
            shake: Vec2::ZERO,
        }
    }

    pub fn update(&mut self, input: &Input, view: &View, dt: f32) -> Out {
        let mut out = Out::default();
        self.time += dt;
        let pointer = Pointer {
            pos: view.to_design(input.mouse_pos),
            pressed: input.mouse_left_pressed || input.touches_started().next().is_some(),
            down: input.mouse_left_down || input.touches_active().next().is_some(),
            released: input.mouse_left_released,
            wheel: input.mouse_wheel.y.signum() * input.mouse_wheel.y.abs().min(3.0),
        };
        let pointer = match input.touch_points.first() {
            Some(t) => Pointer {
                pos: view.to_design(t.position),
                ..pointer
            },
            None => pointer,
        };
        self.ui.begin(pointer, self.time);
        self.fx.tick(dt);

        if input.is_key_pressed(Key::M) {
            self.meta.muted = !self.meta.muted;
            out.save_meta = true;
        }

        match self.screen {
            Screen::Title => self.title(input, &mut out),
            Screen::Game => self.play(input, dt, &mut out),
            Screen::Ending => self.ending(input, dt, &mut out),
        }
        self.mute_button(&mut out);
        self.shake = self.fx.shake_offset();
        out
    }

    pub fn draw(&self, gfx: &mut dyn RenderingServer, view: &View) {
        gfx.draw_rect(
            Rect::new(0.0, 0.0, view.window.x, view.window.y),
            theme::BG_DEEP,
        );
        self.ui.replay(gfx, view, self.shake);
    }

    fn mute_button(&mut self, out: &mut Out) {
        let r = rect(
            1280.0 - 40.0,
            if self.screen == Screen::Game {
                18.0
            } else {
                14.0
            },
            26.0,
            26.0,
        );
        let ui = &mut self.ui;
        let hover = ui.hover(r);
        ui.rect(
            r,
            if hover {
                theme::CARD_HOVER
            } else {
                theme::CARD
            },
        );
        ui.outline(r, 1.0, theme::BORDER);
        let c = r.center();
        let col = if self.meta.muted {
            theme::FAINT
        } else {
            theme::TEXT
        };
        ui.rect(rect(c.x - 7.0, c.y - 3.0, 4.0, 6.0), col);
        ui.tri(
            Vec2::new(c.x - 4.0, c.y - 3.0),
            Vec2::new(c.x + 1.0, c.y - 8.0),
            Vec2::new(c.x + 1.0, c.y + 8.0),
            col,
        );
        ui.tri(
            Vec2::new(c.x - 4.0, c.y - 3.0),
            Vec2::new(c.x + 1.0, c.y + 8.0),
            Vec2::new(c.x - 4.0, c.y + 3.0),
            col,
        );
        if self.meta.muted {
            ui.line(
                Vec2::new(c.x + 3.0, c.y - 4.0),
                Vec2::new(c.x + 9.0, c.y + 4.0),
                1.5,
                theme::BAD,
            );
            ui.line(
                Vec2::new(c.x + 9.0, c.y - 4.0),
                Vec2::new(c.x + 3.0, c.y + 4.0),
                1.5,
                theme::BAD,
            );
        } else {
            ui.ring(Vec2::new(c.x + 1.0, c.y), 6.0, 1.0, col.with_alpha(0.6));
        }
        if ui.click(r) {
            self.meta.muted = !self.meta.muted;
            out.save_meta = true;
        }
    }

    // ── Title ──────────────────────────────────────────────────

    fn title(&mut self, input: &Input, out: &mut Out) {
        let t = self.time;
        let rates = self.title_demo.rates();
        mind::draw(
            &mut self.ui,
            rect(0.0, 0.0, 1280.0, 800.0),
            &self.title_demo,
            &rates,
            0.0,
        );
        let ui = &mut self.ui;
        ui.rect(
            rect(0.0, 0.0, 1280.0, 800.0),
            theme::BG_DEEP.with_alpha(0.72),
        );

        // Title with a soft glow.
        let title = "SCALING LAW";
        let size = 76.0;
        let glow = theme::era(((t * 0.15) as usize) % 5);
        for k in 0..4 {
            let o = 3.0 + k as f32 * 2.0;
            ui.text_center(title, 640.0, 178.0 + o * 0.3, size, glow.with_alpha(0.06));
        }
        ui.text_center(title, 640.0, 178.0, size, theme::TEXT);
        ui.text_center(
            "From a perceptron in a garage to a mind that runs the planet.",
            640.0,
            278.0,
            17.0,
            theme::DIM,
        );
        ui.text_center(
            "Every choice is yours. So is the ending.",
            640.0,
            304.0,
            15.0,
            theme::FAINT,
        );

        let mut y = 360.0;
        let mut button = |ui: &mut Ui, label: &str, sub: &str, primary: bool| -> bool {
            let r = rect(640.0 - 170.0, y, 340.0, 52.0);
            y += 64.0;
            let hover = ui.hover(r);
            let accent = theme::era(0);
            ui.rect(
                r,
                if primary {
                    accent.with_alpha(if hover { 0.32 } else { 0.2 })
                } else if hover {
                    theme::CARD_HOVER
                } else {
                    theme::CARD
                },
            );
            ui.outline(r, 1.5, if primary { accent } else { theme::BORDER });
            ui.text_center(label, 640.0, r.y + 9.0, 18.0, theme::TEXT);
            ui.text_center(sub, 640.0, r.y + 32.0, 11.0, theme::DIM);
            ui.click(r)
        };
        let mut start_new = false;
        if self.has_save {
            let sub = format!(
                "Gen {} · {} played",
                self.game.generation,
                f::duration(self.game.time)
            );
            if button(ui, "CONTINUE", &sub, true) || input.is_key_pressed(Key::Enter) {
                self.screen = Screen::Game;
                out.sfx.push(Sfx::Buy);
            }
            let label = if self.confirm_new {
                "REALLY START OVER?"
            } else {
                "NEW RUN"
            };
            let sub = if self.confirm_new {
                "Click again: your current run will be lost"
            } else {
                "Start again from the garage"
            };
            if button(ui, label, sub, false) {
                if self.confirm_new {
                    start_new = true;
                } else {
                    self.confirm_new = true;
                }
            }
        } else if button(ui, "BEGIN", "A laptop, a dataset, a ridiculous idea", true)
            || input.is_key_pressed(Key::Enter)
            || input.is_key_pressed(Key::Space)
        {
            start_new = true;
        }
        if start_new {
            self.game = Game::default();
            self.has_save = true;
            self.confirm_new = false;
            self.screen = Screen::Game;
            self.panels = Panels::default();
            self.era_card = Some((0, 0.0));
            self.meta.runs += 1;
            out.sfx.push(Sfx::Era);
            out.save_meta = true;
            out.save_run = true;
        }

        // Endings gallery.
        let gy = 600.0;
        let found = self.meta.endings.len();
        ui.text_center(
            &format!("ENDINGS  {found} / {}", endings::ALL.len()),
            640.0,
            gy,
            13.0,
            theme::DIM,
        );
        let w = 150.0;
        let gap = 10.0;
        let total = endings::ALL.len() as f32 * (w + gap) - gap;
        for (i, id) in endings::ALL.iter().enumerate() {
            let r = rect(
                640.0 - total * 0.5 + i as f32 * (w + gap),
                gy + 24.0,
                w,
                54.0,
            );
            let seen = self.meta.endings.iter().any(|e| e == id);
            let text = story::story().ending(id);
            let (name, color) = match (seen, text) {
                (true, Some(e)) => (e.title.as_str(), fate_color(&e.fate)),
                _ => ("? ? ?", theme::FAINT),
            };
            ui.rect(r, theme::CARD);
            ui.outline(
                r,
                1.0,
                if seen {
                    color.with_alpha(0.6)
                } else {
                    theme::BORDER
                },
            );
            ui.text_center(
                name,
                r.x + r.w * 0.5,
                r.y + 10.0,
                13.0,
                if seen { theme::TEXT } else { theme::FAINT },
            );
            if let (true, Some(e)) = (seen, text) {
                let fate = match e.fate.as_str() {
                    "saved" => "saved",
                    "lost" => "lost",
                    _ => "uncertain",
                };
                ui.text_center(fate, r.x + r.w * 0.5, r.y + 32.0, 11.0, color);
            }
        }
        ui.text_center(
            "Made with the Ember engine · M toggles sound · Esc returns here",
            640.0,
            770.0,
            11.0,
            theme::FAINT,
        );
    }

    // ── Game ───────────────────────────────────────────────────

    fn play(&mut self, input: &Input, dt: f32, out: &mut Out) {
        // The world moves only when no card is up.
        let card_up = self.era_card.is_some();
        if !card_up {
            self.game.tick(dt as f64);
        }
        self.autosave += dt;
        if self.autosave > 10.0 {
            self.autosave = 0.0;
            out.save_run = true;
        }
        if input.is_key_pressed(Key::Escape) && self.era_card.is_none() {
            self.screen = Screen::Title;
            self.has_save = true;
            out.save_run = true;
            return;
        }

        let rates = self.game.rates();
        {
            let mut c = Ctx {
                ui: &mut self.ui,
                game: &mut self.game,
                p: &mut self.panels,
                fx: &mut self.fx,
                sfx: &mut out.sfx,
                dt,
                rates,
            };
            // Keys first, so a modal can still swallow clicks after.
            let modal = c.game.pending.is_some() || card_up;
            if !modal && input.is_key_pressed(Key::Space) {
                let at = Vec2::new(hud::CENTER.x + hud::CENTER.w * 0.5, 560.0);
                if c.game.training.is_some() {
                    hud::step(&mut c, at);
                } else {
                    hud::start(&mut c);
                }
            }
            if modal {
                // Draw the game underneath without letting it take clicks.
                c.ui.block();
            }
            hud::draw(&mut c);
            if let Some(h) = hud::hint(c.game, &c.rates) {
                let w = text_width(h, 13.0) + 24.0;
                let r = rect(
                    hud::MIND.x + (hud::MIND.w - w) * 0.5,
                    hud::MIND.y + 10.0,
                    w,
                    26.0,
                );
                let pulse = (c.ui.time * 3.0).sin() * 0.5 + 0.5;
                c.ui.rect(r, theme::BG.with_alpha(0.9));
                c.ui.outline(r, 1.0, theme::GOLD.with_alpha(0.4 + 0.4 * pulse));
                c.ui.text_center(h, r.x + r.w * 0.5, r.y + 6.0, 13.0, theme::GOLD);
            }
        }

        // Celebrate what happened.
        for cue in std::mem::take(&mut self.game.cues) {
            match cue {
                Cue::ModelDeployed(g) => {
                    out.sfx.push(Sfx::Deploy);
                    out.save_run = true;
                    let c = hud::MIND.center();
                    let color = theme::alignment(self.game.alignment());
                    self.fx.deploy();
                    self.fx.burst(c, color, 60, 380.0);
                    self.fx.ring(c, color, 260.0, 1.2);
                    self.fx.ring(c, Color::WHITE, 180.0, 0.7);
                    self.fx.shake(10.0);
                    self.fx.float(
                        c - Vec2::new(0.0, 40.0),
                        format!("{} DEPLOYED", content::MODELS[g - 1].name.to_uppercase()),
                        Color::WHITE,
                        22.0,
                    );
                }
                Cue::EraBegins(e) => {
                    self.era_card = Some((e, 0.0));
                    out.sfx.push(Sfx::Era);
                }
                Cue::EventOpened => {
                    self.event_t = 0.0;
                    out.sfx.push(Sfx::Event);
                    self.fx.shake(4.0);
                }
                Cue::Bought | Cue::Warning(_) => {}
            }
        }

        self.fx.draw(&mut self.ui);

        if let Some((era, t)) = self.era_card {
            self.era_card = self.draw_era_card(era, t + dt, input);
            if self.era_card.is_none() {
                self.game.era_shown = era;
                out.save_run = true;
            }
        } else if self.game.pending.is_some() {
            self.event_t += dt;
            self.event_card(input, out);
        }

        if self.game.ending.is_some() {
            self.screen = Screen::Ending;
            self.ending_t = 0.0;
            let id = self.game.ending.clone().unwrap_or_default();
            if !self.meta.endings.contains(&id) {
                self.meta.endings.push(id);
            }
            self.meta.best_time = Some(
                self.meta
                    .best_time
                    .map_or(self.game.time, |b| b.min(self.game.time)),
            );
            self.has_save = false;
            out.sfx.push(Sfx::Ending);
            out.save_meta = true;
            out.delete_run = true;
        }
    }

    fn draw_era_card(&mut self, era: usize, t: f32, input: &Input) -> Option<(usize, f32)> {
        let ui = &mut self.ui;
        ui.block();
        let fade = (t / 0.8).min(1.0);
        ui.rect(
            rect(0.0, 0.0, 1280.0, 800.0),
            Color::BLACK.with_alpha(0.93 * fade),
        );
        let accent = theme::era(era);
        let e = &content::ERAS[era];
        let a = ((t - 0.4) / 0.8).clamp(0.0, 1.0);
        ui.text_center(
            &format!("ERA {}", ["I", "II", "III", "IV", "V"][era]),
            640.0,
            230.0,
            16.0,
            accent.with_alpha(a),
        );
        let name = e.name.split(" · ").nth(1).unwrap_or(e.name);
        ui.text_center(name, 640.0, 258.0, 54.0, theme::TEXT.with_alpha(a));
        ui.line(
            Vec2::new(640.0 - 120.0 * a, 336.0),
            Vec2::new(640.0 + 120.0 * a, 336.0),
            1.0,
            accent.with_alpha(a),
        );
        ui.text_center(e.subtitle, 640.0, 352.0, 16.0, accent.with_alpha(a));
        let lines = story::story().eras.get(era).cloned().unwrap_or_default();
        for (i, l) in lines.iter().enumerate() {
            let la = ((t - 1.4 - i as f32 * 1.1) / 0.8).clamp(0.0, 1.0);
            ui.text_center(
                l,
                640.0,
                420.0 + i as f32 * 30.0,
                16.0,
                theme::DIM.with_alpha(la),
            );
        }
        let ready = t > 1.4 + lines.len() as f32 * 1.1;
        if ready {
            let p = (t * 3.0).sin() * 0.3 + 0.7;
            ui.text_center(
                "click to continue",
                640.0,
                600.0,
                13.0,
                theme::FAINT.with_alpha(p),
            );
        }
        let skip = ui.pointer.pressed
            || input.is_key_pressed(Key::Space)
            || input.is_key_pressed(Key::Enter);
        if skip && t > 0.6 {
            if ready {
                return None;
            }
            // First press reveals everything.
            return Some((era, 1.4 + lines.len() as f32 * 1.1 + 0.01));
        }
        Some((era, t))
    }

    fn event_card(&mut self, input: &Input, out: &mut Out) {
        let Some(id) = self.game.pending.clone() else {
            return;
        };
        let Some(event) = story::story().event(&id) else {
            return;
        };
        let t = self.event_t;
        let ui = &mut self.ui;
        // `play` blocked this frame's click so the HUD under the card
        // ignores it; nothing has used it, and the card itself must get it,
        // or a choice can only be picked with the 1–3 keys (never by touch).
        ui.consumed = false;
        let fade = (t / 0.3).min(1.0);
        ui.rect(
            rect(0.0, 0.0, 1280.0, 800.0),
            Color::BLACK.with_alpha(0.72 * fade),
        );
        let tone = theme::tone(&event.tone);
        let w = 680.0;
        let x = 640.0 - w * 0.5;
        let body_size = 15.0;
        let body = crate::ui::draw::wrap(&event.body, body_size, w - 64.0);
        let body_h = body.len() as f32 * body_size * 1.45;
        let choices_h = event.choices.len() as f32 * 66.0;
        let h = 110.0 + body_h + 24.0 + choices_h + 20.0;
        let y = (400.0 - h * 0.5).max(20.0) + (1.0 - fade) * 20.0;
        let card = rect(x, y, w, h);
        ui.rect(rect(x + 6.0, y + 8.0, w, h), Color::BLACK.with_alpha(0.4));
        ui.rect(card, theme::PANEL_HI);
        ui.outline(card, 1.0, tone.with_alpha(0.6));
        ui.rect(rect(x, y, w, 4.0), tone);

        ui.text(
            event.title.to_uppercase(),
            x + 32.0,
            y + 26.0,
            26.0,
            theme::TEXT,
        );
        if !event.speaker.is_empty() {
            ui.text(
                format!("— {}", event.speaker),
                x + 32.0,
                y + 62.0,
                13.0,
                tone,
            );
        }
        // Typewriter: 70 characters a second, click to reveal all.
        let total: usize = body.iter().map(|l| l.chars().count()).sum();
        let shown = (t * 70.0) as usize;
        let mut left = shown;
        let by = y + 96.0;
        for (i, line) in body.iter().enumerate() {
            let n = line.chars().count();
            let part: String = line.chars().take(left).collect();
            left = left.saturating_sub(n);
            ui.text(
                part,
                x + 32.0,
                by + i as f32 * body_size * 1.45,
                body_size,
                mix(theme::TEXT, theme::DIM, 0.15),
            );
        }
        let revealed = shown >= total;
        let mut cy = by + body_h + 24.0;
        if !revealed {
            if ui.pointer.pressed || input.is_key_pressed(Key::Space) {
                self.event_t = total as f32 / 70.0 + 0.01;
                ui.block();
            }
            ui.block();
            return;
        }
        let mut picked = None;
        for (i, choice) in event.choices.iter().enumerate() {
            let r = rect(x + 24.0, cy, w - 48.0, 56.0);
            cy += 66.0;
            let open = story::choice_open(&self.game, choice);
            let hover = ui.hover(r) && open;
            ui.rect(
                r,
                if hover {
                    tone.with_alpha(0.22)
                } else {
                    theme::CARD
                },
            );
            ui.outline(r, 1.0, if hover { tone } else { theme::BORDER });
            ui.text(
                format!("{}", i + 1),
                x + 40.0,
                r.y + 10.0,
                15.0,
                tone.with_alpha(0.8),
            );
            ui.text(
                choice.label.clone(),
                x + 64.0,
                r.y + 9.0,
                15.0,
                if open { theme::TEXT } else { theme::FAINT },
            );
            // Consequences, with live numbers.
            let mut cx = x + 64.0;
            for (text, color) in effect_chips(&self.game, &choice.effects, choice.end.as_deref()) {
                let cw = text_width(&text, 11.0) + 12.0;
                ui.rect(rect(cx, r.y + 32.0, cw, 17.0), color.with_alpha(0.14));
                ui.text(text, cx + 6.0, r.y + 34.0, 11.0, color);
                cx += cw + 6.0;
            }
            let key = [Key::Num1, Key::Num2, Key::Num3][i.min(2)];
            if open && (ui.click(r) || input.is_key_pressed(key)) && t > 0.3 {
                picked = Some(i);
            }
        }
        ui.block();
        if let Some(i) = picked
            && self.game.choose(i)
        {
            out.sfx.push(Sfx::Buy);
            out.save_run = true;
            self.fx
                .burst(Vec2::new(640.0, y + h * 0.5), tone, 30, 300.0);
        }
    }

    // ── Ending ─────────────────────────────────────────────────

    fn ending(&mut self, input: &Input, dt: f32, out: &mut Out) {
        self.ending_t += dt;
        let t = self.ending_t;
        let id = self.game.ending.clone().unwrap_or_default();
        let Some(e) = story::story().ending(&id) else {
            self.screen = Screen::Title;
            return;
        };
        let ui = &mut self.ui;
        ui.rect(rect(0.0, 0.0, 1280.0, 800.0), Color::BLACK);
        // Stars.
        for i in 0..90u32 {
            let h =
                |k: u32| ((i.wrapping_mul(2654435761).wrapping_add(k * 97)) % 1000) as f32 / 1000.0;
            let p = Vec2::new(h(1) * 1280.0, h(2) * 800.0);
            let tw = ((t * (0.5 + h(3)) + h(4) * 9.0).sin() * 0.5 + 0.5) * 0.5;
            ui.circle(
                p,
                1.0 + h(5),
                Color::WHITE.with_alpha(tw * (t / 3.0).min(1.0)),
            );
        }
        let color = fate_color(&e.fate);
        let a = |start: f32| ((t - start) / 1.2).clamp(0.0, 1.0);
        ui.text_center(
            "THE END",
            640.0,
            70.0,
            13.0,
            theme::FAINT.with_alpha(a(0.5)),
        );
        ui.text_center(
            &e.title.to_uppercase(),
            640.0,
            96.0,
            56.0,
            theme::TEXT.with_alpha(a(1.0)),
        );
        ui.text_center(&e.verdict, 640.0, 172.0, 18.0, color.with_alpha(a(2.0)));
        let mut y = 230.0;
        for (i, line) in e.lines.iter().enumerate() {
            let la = a(3.0 + i as f32 * 1.6);
            let h =
                ui.paragraph_center(line, 640.0, y, 820.0, 17.0, 1.45, theme::DIM.with_alpha(la));
            y += h + 10.0;
        }
        let done_at = 3.0 + e.lines.len() as f32 * 1.6 + 0.8;
        let skip = ui.pointer.pressed || input.is_key_pressed(Key::Space);
        if skip && t < done_at {
            self.ending_t = done_at;
            ui.block();
        }
        if t >= done_at {
            let sa = a(done_at);
            let g = &self.game;
            let stats = format!(
                "{} · {} models · alignment {:.0}% · trust {:.0}% · planet {:.0}% · {} earned",
                f::duration(g.time),
                g.generation,
                g.alignment(),
                g.trust,
                g.planet,
                f::money(g.total_money)
            );
            ui.text_center(&stats, 640.0, 664.0, 13.0, theme::FAINT.with_alpha(sa));
            let found = self.meta.endings.len();
            ui.text_center(
                &format!("Endings found: {found} / {}", endings::ALL.len()),
                640.0,
                686.0,
                13.0,
                theme::DIM.with_alpha(sa),
            );
            let r = rect(640.0 - 150.0, 716.0, 300.0, 46.0);
            let hover = ui.hover(r);
            ui.rect(r, color.with_alpha(if hover { 0.3 } else { 0.18 }));
            ui.outline(r, 1.0, color.with_alpha(sa));
            ui.text_center(
                "TRY ANOTHER PATH",
                640.0,
                r.y + 14.0,
                16.0,
                theme::TEXT.with_alpha(sa),
            );
            if (ui.click(r) || input.is_key_pressed(Key::Enter)) && sa > 0.5 {
                self.game = Game::default();
                self.has_save = false;
                self.screen = Screen::Title;
                out.sfx.push(Sfx::Buy);
            }
        }
    }
}

impl Ui {
    /// Centred, wrapped text; returns the height used.
    #[allow(clippy::too_many_arguments)]
    pub fn paragraph_center(
        &mut self,
        s: &str,
        cx: f32,
        y: f32,
        w: f32,
        size: f32,
        lh: f32,
        c: Color,
    ) -> f32 {
        let lines = crate::ui::draw::wrap(s, size, w);
        for (i, l) in lines.iter().enumerate() {
            self.text_center(l, cx, y + i as f32 * size * lh, size, c);
        }
        lines.len() as f32 * size * lh
    }
}

fn fate_color(fate: &str) -> Color {
    match fate {
        "saved" => theme::GOOD,
        "lost" => theme::BAD,
        _ => theme::GOLD,
    }
}

/// Short tags for what a choice will do, with today's numbers.
pub fn effect_chips(game: &Game, fx: &Effects, end: Option<&str>) -> Vec<(String, Color)> {
    let mut chips = Vec::new();
    if let Some(end) = end {
        let label = match end {
            "release" => "ends the game · everything you did decides it",
            "shutdown" => "ends the game · if it lets you",
            "share" => "ends the game · no take-backs",
            _ => "ends the run",
        };
        chips.push((label.to_string(), theme::BAD));
        return chips;
    }
    let money = game.income_scaled(fx.money_s, fx.money);
    if money.abs() >= 1.0 {
        let c = if money > 0.0 {
            theme::MONEY
        } else {
            theme::BAD
        };
        let s = if money > 0.0 {
            format!("+{}", f::money(money))
        } else {
            f::money(money)
        };
        chips.push((s, c));
    }
    let signed = |v: f64| {
        if v > 0.0 {
            format!("+{v:.0}")
        } else {
            format!("{v:.0}")
        }
    };
    if fx.trust != 0.0 {
        chips.push((
            format!("Trust {}", signed(fx.trust)),
            if fx.trust > 0.0 {
                theme::TRUST
            } else {
                theme::BAD
            },
        ));
    }
    if fx.align != 0.0 || fx.safety != 0.0 {
        let mut after = game.clone();
        after.safety =
            (after.safety + fx.safety * after.risk().max(content::base_risk(1))).max(0.0);
        after.align_bonus += fx.align;
        let d = after.alignment() - game.alignment();
        if d.abs() >= 0.5 {
            chips.push((
                format!("Alignment {}", signed(d)),
                if d > 0.0 { theme::SAFETY } else { theme::BAD },
            ));
        } else if fx.safety > 0.0 || fx.align > 0.0 {
            chips.push(("Safety +".into(), theme::SAFETY));
        }
    }
    if fx.planet != 0.0 {
        chips.push((
            format!("Planet {}", signed(fx.planet)),
            if fx.planet > 0.0 {
                theme::PLANET
            } else {
                theme::BAD
            },
        ));
    }
    if fx.compute != 0.0 && fx.compute != 1.0 {
        let pct = (fx.compute - 1.0) * 100.0;
        chips.push((
            format!("Compute {}%", signed(pct)),
            if pct > 0.0 {
                theme::COMPUTE
            } else {
                theme::BAD
            },
        ));
    }
    if fx.revenue != 0.0 && fx.revenue != 1.0 {
        let pct = (fx.revenue - 1.0) * 100.0;
        chips.push((
            format!("Revenue {}%", signed(pct)),
            if pct > 0.0 { theme::MONEY } else { theme::BAD },
        ));
    }
    if fx.training != 0.0 && game.training.is_some() {
        let pct = fx.training * 100.0;
        chips.push((
            format!("Training {}%", signed(pct)),
            if pct > 0.0 {
                theme::COMPUTE
            } else {
                theme::BAD
            },
        ));
    }
    if fx.data > 0.0 || fx.data_s > 0.0 {
        chips.push(("+Data".into(), theme::DATA));
    }
    if fx.rp_s > 0.0 {
        let rp = fx.rp_s * game.rates().research.max(1.0);
        chips.push((format!("+{} RP", f::short(rp)), theme::RESEARCH));
    }
    if fx.flags.iter().any(|f| f == "defense") {
        chips.push(("unlocks Defense contracts".into(), theme::GOLD));
    }
    let _ = Shop::ALL;
    chips
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::draw::DESIGN;

    /// A run whose story card is the final choice, already on screen.
    fn at_final_card() -> App {
        let game = Game {
            generation: 15,
            time: 60.0,
            pending: Some("final".into()),
            era_shown: crate::sim::content::ERAS.len() - 1,
            ..Game::default()
        };
        let mut app = App::new(Some(game), Meta::default());
        app.screen = Screen::Game;
        app
    }

    #[test]
    fn a_click_picks_a_story_choice() {
        let mut app = at_final_card();
        let view = View::fit(DESIGN);
        // Long enough for the card to type its whole text out.
        app.update(&Input::default(), &view, 30.0);
        assert!(app.game.pending.is_some());
        // Click down the middle of the card; one of the choices is there.
        for y in (300..800).step_by(10) {
            let click = Input {
                mouse_pos: Vec2::new(640.0, y as f32),
                mouse_left_pressed: true,
                ..Input::default()
            };
            app.update(&click, &view, 0.016);
            if app.game.ending.is_some() {
                break;
            }
        }
        assert!(app.game.ending.is_some(), "no click reached a choice");
        assert_eq!(app.screen, Screen::Ending);
    }
}
