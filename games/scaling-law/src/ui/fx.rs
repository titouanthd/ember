//! Juice in design space: floating numbers, sparks, rings, the screen
//! shake and a few tweens (stdlib `Tween`, ADR-057).

use ember::prelude::*;
use ember_stdlib::tween::{Ease, Tween};

use super::draw::Ui;

struct Float {
    pos: Vec2,
    text: String,
    color: Color,
    life: f32,
    size: f32,
}

struct Spark {
    pos: Vec2,
    vel: Vec2,
    color: Color,
    life: f32,
    max: f32,
}

struct RingFx {
    pos: Vec2,
    color: Color,
    life: f32,
    max: f32,
    radius: f32,
}

pub struct Fx {
    floats: Vec<Float>,
    sparks: Vec<Spark>,
    rings: Vec<RingFx>,
    shake: f32,
    seed: u32,
    /// Squash of the gradient button after a press.
    pub press: Tween<f32>,
    /// Flash over the mind when a model deploys.
    pub flash: Tween<f32>,
    /// Bump on the money counter after a purchase.
    pub money_pop: Tween<f32>,
}

impl Default for Fx {
    fn default() -> Self {
        Self {
            floats: Vec::new(),
            sparks: Vec::new(),
            rings: Vec::new(),
            shake: 0.0,
            seed: 7,
            press: Tween::done(0.0),
            flash: Tween::done(0.0),
            money_pop: Tween::done(0.0),
        }
    }
}

impl Fx {
    fn rand(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn float(&mut self, pos: Vec2, text: impl Into<String>, color: Color, size: f32) {
        let jitter = Vec2::new((self.rand() - 0.5) * 30.0, (self.rand() - 0.5) * 8.0);
        self.floats.push(Float {
            pos: pos + jitter,
            text: text.into(),
            color,
            life: 1.1,
            size,
        });
        if self.floats.len() > 40 {
            self.floats.remove(0);
        }
    }

    pub fn burst(&mut self, pos: Vec2, color: Color, count: usize, speed: f32) {
        for _ in 0..count {
            let a = self.rand() * std::f32::consts::TAU;
            let s = speed * (0.3 + self.rand() * 0.7);
            let life = 0.5 + self.rand() * 0.7;
            self.sparks.push(Spark {
                pos,
                vel: Vec2::new(a.cos(), a.sin()) * s,
                color,
                life,
                max: life,
            });
        }
    }

    pub fn ring(&mut self, pos: Vec2, color: Color, radius: f32, life: f32) {
        self.rings.push(RingFx {
            pos,
            color,
            life,
            max: life,
            radius,
        });
    }

    pub fn shake(&mut self, amount: f32) {
        self.shake = self.shake.max(amount);
    }

    pub fn press(&mut self) {
        self.press = Tween::new(1.0, 0.0, 0.18).ease(Ease::QuadOut);
    }

    pub fn deploy(&mut self) {
        self.flash = Tween::new(1.0, 0.0, 1.2).ease(Ease::CubicOut);
    }

    pub fn pop_money(&mut self) {
        self.money_pop = Tween::new(1.0, 0.0, 0.25).ease(Ease::BackOut);
    }

    pub fn tick(&mut self, dt: f32) {
        for f in &mut self.floats {
            f.pos.y -= 38.0 * dt;
            f.life -= dt;
        }
        self.floats.retain(|f| f.life > 0.0);
        for s in &mut self.sparks {
            s.vel *= 1.0 - (2.5 * dt).min(1.0);
            s.pos += s.vel * dt;
            s.life -= dt;
        }
        self.sparks.retain(|s| s.life > 0.0);
        for r in &mut self.rings {
            r.life -= dt;
        }
        self.rings.retain(|r| r.life > 0.0);
        self.shake = (self.shake - dt * 18.0).max(0.0);
        self.press.tick(dt);
        self.flash.tick(dt);
        self.money_pop.tick(dt);
    }

    pub fn shake_offset(&mut self) -> Vec2 {
        if self.shake <= 0.0 {
            return Vec2::ZERO;
        }
        let s = self.shake;
        Vec2::new((self.rand() - 0.5) * s, (self.rand() - 0.5) * s)
    }

    pub fn draw(&self, ui: &mut Ui) {
        for r in &self.rings {
            let t = 1.0 - r.life / r.max;
            ui.ring(
                r.pos,
                r.radius * (0.2 + t),
                2.0,
                r.color.with_alpha(1.0 - t),
            );
        }
        for s in &self.sparks {
            let a = s.life / s.max;
            ui.circle(s.pos, 1.0 + 2.0 * a, s.color.with_alpha(a));
        }
        for f in &self.floats {
            let a = (f.life / 1.1).min(1.0);
            ui.text_center(
                &f.text,
                f.pos.x + 1.0,
                f.pos.y + 1.0,
                f.size,
                Color::BLACK.with_alpha(a * 0.6),
            );
            ui.text_center(&f.text, f.pos.x, f.pos.y, f.size, f.color.with_alpha(a));
        }
    }
}
