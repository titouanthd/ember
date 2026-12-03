//! Colours. A dark lab terminal; one accent per era, and the alignment
//! hue (cyan when the model can be trusted, red when it cannot).

use ember::prelude::Color;

use super::draw::mix;

pub const BG: Color = Color::new(0.035, 0.04, 0.06, 1.0);
pub const BG_DEEP: Color = Color::new(0.015, 0.018, 0.03, 1.0);
pub const PANEL: Color = Color::new(0.065, 0.075, 0.105, 0.96);
pub const PANEL_HI: Color = Color::new(0.09, 0.105, 0.145, 1.0);
pub const CARD: Color = Color::new(0.085, 0.095, 0.13, 1.0);
pub const CARD_HOVER: Color = Color::new(0.12, 0.135, 0.18, 1.0);
pub const BORDER: Color = Color::new(0.17, 0.19, 0.25, 1.0);
pub const TEXT: Color = Color::new(0.90, 0.92, 0.95, 1.0);
pub const DIM: Color = Color::new(0.52, 0.56, 0.64, 1.0);
pub const FAINT: Color = Color::new(0.30, 0.33, 0.40, 1.0);
pub const GOOD: Color = Color::new(0.35, 0.90, 0.62, 1.0);
pub const BAD: Color = Color::new(1.0, 0.38, 0.38, 1.0);
pub const GOLD: Color = Color::new(1.0, 0.80, 0.35, 1.0);
pub const MONEY: Color = Color::new(0.45, 0.95, 0.55, 1.0);
pub const COMPUTE: Color = Color::new(0.40, 0.75, 1.0, 1.0);
pub const DATA: Color = Color::new(0.80, 0.55, 1.0, 1.0);
pub const RESEARCH: Color = Color::new(1.0, 0.72, 0.35, 1.0);
pub const SAFETY: Color = Color::new(0.35, 0.95, 0.90, 1.0);
pub const POWER: Color = Color::new(1.0, 0.90, 0.40, 1.0);
pub const TRUST: Color = Color::new(0.55, 0.75, 1.0, 1.0);
pub const PLANET: Color = Color::new(0.35, 0.85, 0.55, 1.0);

/// Accent colour of era `era` (0–4).
pub fn era(era: usize) -> Color {
    match era {
        0 => Color::new(0.55, 0.85, 1.0, 1.0),
        1 => Color::new(0.45, 0.65, 1.0, 1.0),
        2 => Color::new(0.65, 0.50, 1.0, 1.0),
        3 => Color::new(0.95, 0.55, 0.85, 1.0),
        _ => Color::new(1.0, 0.78, 0.45, 1.0),
    }
}

/// The mind's colour at alignment `a` (0–100).
pub fn alignment(a: f64) -> Color {
    let t = (a / 100.0) as f32;
    let red = Color::new(1.0, 0.25, 0.30, 1.0);
    let amber = Color::new(1.0, 0.70, 0.30, 1.0);
    let cyan = Color::new(0.30, 0.95, 1.0, 1.0);
    if t < 0.5 {
        mix(red, amber, t * 2.0)
    } else {
        mix(amber, cyan, (t - 0.5) * 2.0)
    }
}

/// A 0–100 meter's colour: red low, amber middle, green high.
pub fn meter(v: f64) -> Color {
    let t = (v / 100.0) as f32;
    if t < 0.5 {
        mix(BAD, GOLD, t * 2.0)
    } else {
        mix(GOLD, GOOD, (t - 0.5) * 2.0)
    }
}

pub fn tone(tone: &str) -> Color {
    match tone {
        "good" => GOOD,
        "bad" => Color::new(1.0, 0.55, 0.35, 1.0),
        "dread" => BAD,
        _ => Color::new(0.55, 0.75, 1.0, 1.0),
    }
}
