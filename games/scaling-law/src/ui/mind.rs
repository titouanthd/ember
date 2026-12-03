//! The centre picture. Eras I–III show the network itself, a layer per
//! generation, with signals racing along its edges while it trains.
//! From Meridian on the picture pulls back to the planet: your
//! datacenters light it up, the sea darkens as it is damaged, and an
//! orbital ring appears when you build one.

use ember::prelude::*;
use ember_core::math::Rect as R;

use super::draw::{Ui, mix};
use super::theme;
use crate::sim::content;
use crate::sim::{Game, Rates};

/// Generation from which the planet replaces the network.
pub const GLOBE_FROM: usize = 9;

fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 16;
    (x & 0xFFFF) as f32 / 65535.0
}

pub fn draw(ui: &mut Ui, area: R, game: &Game, rates: &Rates, flash: f32) {
    ui.rect(area, theme::BG_DEEP);
    // Faint grid.
    let grid = theme::FAINT.with_alpha(0.12);
    let mut x = area.x;
    while x < area.x + area.w {
        ui.line(
            Vec2::new(x, area.y),
            Vec2::new(x, area.y + area.h),
            1.0,
            grid,
        );
        x += 32.0;
    }
    let mut y = area.y;
    while y < area.y + area.h {
        ui.line(
            Vec2::new(area.x, y),
            Vec2::new(area.x + area.w, y),
            1.0,
            grid,
        );
        y += 32.0;
    }
    if game.generation >= GLOBE_FROM {
        globe(ui, area, game, rates);
    } else {
        network(ui, area, game, rates);
    }
    if flash > 0.0 {
        ui.rect(
            area,
            theme::alignment(game.alignment()).with_alpha(flash * 0.35),
        );
    }
    ui.outline(area, 1.0, theme::BORDER);
}

fn network(ui: &mut Ui, area: R, game: &Game, rates: &Rates) {
    let t = ui.time;
    let g = game.generation;
    let color = theme::alignment(game.alignment());
    let layers = 2 + g.min(6);
    let widest = (3 + g).min(9);
    let training = game.training.is_some();
    let speed = if training {
        0.6 + (rates.train_compute.log10().max(0.0) as f32 / 30.0)
    } else {
        0.25
    };

    // Node positions.
    let mut nodes: Vec<Vec<Vec2>> = Vec::new();
    let pad = 44.0;
    for l in 0..layers {
        let lx = area.x + pad + (area.w - 2.0 * pad) * l as f32 / (layers - 1) as f32;
        // Taper: fewer nodes at the ends.
        let mid = 1.0 - ((l as f32 / (layers - 1) as f32) - 0.5).abs() * 1.1;
        let n = ((widest as f32 * (0.45 + 0.55 * mid)).round() as usize).max(1);
        let n = if l == layers - 1 { 1.max(n / 3) } else { n };
        let span = (area.h - 2.0 * pad) * (n as f32 / 9.0).min(1.0);
        let mut col = Vec::new();
        for i in 0..n {
            let fy = if n == 1 {
                0.5
            } else {
                i as f32 / (n - 1) as f32
            };
            let wobble = (t * 0.7 + (l * 7 + i) as f32).sin() * 1.5;
            col.push(Vec2::new(
                lx,
                area.y + area.h * 0.5 - span * 0.5 + span * fy + wobble,
            ));
        }
        nodes.push(col);
    }

    // Edges and pulses.
    let mut k: u32 = 0;
    for l in 0..layers - 1 {
        for a in &nodes[l] {
            for b in &nodes[l + 1] {
                k += 1;
                ui.line(*a, *b, 1.0, color.with_alpha(0.07));
                let h = hash(k);
                if training || h < 0.25 {
                    let phase = (t * speed + h * 7.0) % 1.0;
                    if hash(k ^ 0xA5A5) < if training { 0.35 } else { 0.08 } {
                        let p = *a + (*b - *a) * phase;
                        ui.circle(p, 3.0, color.with_alpha(0.15));
                        ui.circle(p, 1.4, mix(color, Color::WHITE, 0.5));
                    }
                }
            }
        }
    }
    for (l, col) in nodes.iter().enumerate() {
        for (i, p) in col.iter().enumerate() {
            let beat = ((t * 2.0 + (l * 3 + i) as f32 * 0.7).sin() * 0.5 + 0.5)
                * if training { 1.0 } else { 0.4 };
            ui.circle(*p, 9.0 + beat * 4.0, color.with_alpha(0.08 + beat * 0.08));
            ui.circle(*p, 5.0, theme::BG_DEEP);
            ui.ring(*p, 5.0, 1.5, color);
            ui.circle(*p, 2.0 + beat * 1.5, color.with_alpha(0.6 + beat * 0.4));
        }
    }
    if g == 0 {
        ui.text_center(
            "an untrained perceptron",
            area.x + area.w * 0.5,
            area.y + area.h - 30.0,
            13.0,
            theme::DIM,
        );
    }
}

/// Smooth fake continents: true where `(lat, lon)` (radians) is land.
fn land(lat: f32, lon: f32) -> bool {
    let v = (lon * 2.0 + 0.5).sin() * (lat * 3.0).cos()
        + 0.6 * (lon * 3.0 - lat * 2.0 + 1.3).sin()
        + 0.4 * (lon * 5.0 + lat * 4.0).cos()
        - 0.15 * lat.abs() * 2.0;
    v > 0.35 && lat.abs() < 1.3
}

fn globe(ui: &mut Ui, area: R, game: &Game, rates: &Rates) {
    let t = ui.time;
    let c = area.center() + Vec2::new(0.0, 4.0);
    let radius = area.h.min(area.w) * 0.36;
    let health = (game.planet / 100.0) as f32;
    let mind = theme::alignment(game.alignment());
    let rot = t * 0.12;
    let tilt: f32 = 0.35;

    // Atmosphere.
    for i in 0..6 {
        let r = radius + 4.0 + i as f32 * 5.0;
        let atmo = mix(
            Color::new(0.8, 0.45, 0.25, 1.0),
            Color::new(0.35, 0.7, 1.0, 1.0),
            health,
        );
        ui.circle(c, r, atmo.with_alpha(0.05));
    }
    let sea = mix(
        Color::new(0.16, 0.10, 0.08, 1.0),
        Color::new(0.06, 0.20, 0.42, 1.0),
        health,
    );
    ui.circle(c, radius, sea);

    let project = |lat: f32, lon: f32| -> (Vec2, f32) {
        let x = lat.cos() * (lon + rot).sin();
        let y0 = -lat.sin();
        let z0 = lat.cos() * (lon + rot).cos();
        // Tilt towards the viewer.
        let y = y0 * tilt.cos() - z0 * tilt.sin();
        let z = y0 * tilt.sin() + z0 * tilt.cos();
        (c + Vec2::new(x, y) * radius, z)
    };

    let green = mix(
        Color::new(0.45, 0.33, 0.20, 1.0),
        Color::new(0.25, 0.75, 0.40, 1.0),
        health,
    );
    let step = 0.11f32;
    let mut lat = -1.45f32;
    while lat < 1.45 {
        let ring = (std::f32::consts::TAU * lat.cos() / step).max(6.0) as i32;
        for j in 0..ring {
            let lon = j as f32 / ring as f32 * std::f32::consts::TAU;
            if !land(lat, lon) {
                continue;
            }
            let (p, z) = project(lat, lon);
            if z > 0.0 {
                ui.circle(p, 1.2 + z * 1.4, green.with_alpha(0.35 + z * 0.65));
            }
        }
        lat += step;
    }

    // Datacenter lights, more with each building, joined by links.
    let buildings: u32 = game.hardware.iter().skip(3).sum();
    let lights = (buildings / 2 + 6).min(90);
    let mut prev: Option<Vec2> = None;
    let mut placed = 0;
    let mut k = 0u32;
    while placed < lights && k < 4000 {
        k += 1;
        let la = (hash(k * 3) - 0.5) * 2.4;
        let lo = hash(k * 7 + 1) * std::f32::consts::TAU;
        if !land(la, lo) {
            continue;
        }
        placed += 1;
        let (p, z) = project(la, lo);
        if z <= 0.0 {
            prev = None;
            continue;
        }
        let blink = ((t * 3.0 + hash(k) * 9.0).sin() * 0.5 + 0.5) * 0.6 + 0.4;
        if let Some(q) = prev
            && (q - p).length() < radius * 0.9
        {
            ui.line(q, p, 1.0, mind.with_alpha(0.25 * z));
        }
        ui.circle(p, 4.0, mind.with_alpha(0.18 * z * blink));
        ui.circle(p, 1.6, mix(mind, Color::WHITE, 0.4).with_alpha(z * blink));
        prev = Some(p);
    }

    // Shading on the night side.
    ui.ring(
        c,
        radius,
        2.0,
        Color::new(0.6, 0.8, 1.0, 0.25 * health + 0.05),
    );

    // Orbital ring.
    if game.count(crate::sim::Shop::Hardware, 8) > 0 {
        let n = 72;
        let mut last: Option<(Vec2, f32)> = None;
        for i in 0..=n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU + t * 0.05;
            let p = c + Vec2::new(a.cos() * radius * 1.45, a.sin() * radius * 0.32);
            let front = a.sin() > 0.0;
            if let Some((q, _)) = last {
                ui.line(
                    q,
                    p,
                    2.0,
                    theme::GOLD.with_alpha(if front { 0.7 } else { 0.25 }),
                );
            }
            last = Some((p, 0.0));
        }
    }

    let label = if rates.planet < -0.001 {
        format!("planet {:.0}% · falling", game.planet)
    } else if rates.planet > 0.001 {
        format!("planet {:.0}% · healing", game.planet)
    } else {
        format!("planet {:.0}%", game.planet)
    };
    ui.text_center(
        &label,
        area.x + area.w * 0.5,
        area.y + area.h - 24.0,
        12.0,
        theme::meter(game.planet),
    );
    let _ = content::MODELS.len();
}
