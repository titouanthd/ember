//! A small immediate-mode UI. Each frame, `process` lays the screen out
//! in a fixed 1280×800 design space, answers clicks on the way, and
//! records draw commands; `draw` replays them through the
//! `RenderingServer`, scaled to the window so text stays crisp at any
//! size (no letterbox blur).
//!
//! The font is DejaVu Sans Mono, so text width is `chars × 0.602 × size`
//! and layout needs no renderer.

use ember::prelude::*;
use ember_core::math::Rect as R;

pub const DESIGN: Vec2 = Vec2::new(1280.0, 800.0);

/// Advance of one DejaVu Sans Mono glyph, in font-size units.
pub const GLYPH: f32 = 0.602;

#[derive(Debug, Clone)]
pub enum Cmd {
    Rect(R, Color),
    Outline(R, f32, Color),
    Circle(Vec2, f32, Color),
    Ring(Vec2, f32, f32, Color),
    Line(Vec2, Vec2, f32, Color),
    Tri(Vec2, Vec2, Vec2, Color),
    /// Text with its baseline at `pos.y`.
    Text(String, Vec2, f32, Color),
    Clip(R),
    Unclip,
}

/// Maps the design space onto the window.
#[derive(Debug, Clone, Copy)]
pub struct View {
    pub scale: f32,
    pub offset: Vec2,
    pub window: Vec2,
}

impl View {
    pub fn fit(window: Vec2) -> Self {
        let w = if window.x > 0.0 && window.y > 0.0 {
            window
        } else {
            DESIGN
        };
        let scale = (w.x / DESIGN.x).min(w.y / DESIGN.y);
        let offset = (w - DESIGN * scale) * 0.5;
        Self {
            scale,
            offset,
            window: w,
        }
    }

    pub fn to_design(&self, p: Vec2) -> Vec2 {
        (p - self.offset) / self.scale
    }

    fn pt(&self, p: Vec2) -> Vec2 {
        p * self.scale + self.offset
    }

    fn rect(&self, r: R) -> R {
        R::new(
            r.x * self.scale + self.offset.x,
            r.y * self.scale + self.offset.y,
            r.w * self.scale,
            r.h * self.scale,
        )
    }
}

pub fn text_width(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * GLYPH * size
}

/// Splits `text` into lines no wider than `width` (words kept whole;
/// `\n` starts a new paragraph).
pub fn wrap(text: &str, size: f32, width: f32) -> Vec<String> {
    let max = ((width / (GLYPH * size)).floor() as usize).max(4);
    let mut out = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let extra = if line.is_empty() { 0 } else { 1 };
            if line.chars().count() + extra + word.chars().count() > max && !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        out.push(line);
    }
    out
}

/// Pointer state for one frame, in design space.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pointer {
    pub pos: Vec2,
    pub pressed: bool,
    pub down: bool,
    pub released: bool,
    pub wheel: f32,
}

#[derive(Default)]
pub struct Ui {
    pub cmds: Vec<Cmd>,
    pub pointer: Pointer,
    /// A click was used this frame (by a button or a blocking overlay).
    pub consumed: bool,
    /// Something under the pointer wants a hand cursor (unused natively).
    pub hot: bool,
    pub time: f32,
}

impl Ui {
    pub fn begin(&mut self, pointer: Pointer, time: f32) {
        self.cmds.clear();
        self.pointer = pointer;
        self.consumed = false;
        self.hot = false;
        self.time = time;
    }

    pub fn hover(&self, r: R) -> bool {
        r.contains(self.pointer.pos)
    }

    /// A press inside `r` that nothing has used yet. Uses it.
    pub fn click(&mut self, r: R) -> bool {
        if !self.consumed && self.pointer.pressed && self.hover(r) {
            self.consumed = true;
            return true;
        }
        false
    }

    /// Swallows every click this frame (modal overlays).
    pub fn block(&mut self) {
        if self.pointer.pressed {
            self.consumed = true;
        }
    }

    // ── Primitives ─────────────────────────────────────────────

    pub fn rect(&mut self, r: R, c: Color) {
        self.cmds.push(Cmd::Rect(r, c));
    }

    pub fn outline(&mut self, r: R, t: f32, c: Color) {
        self.cmds.push(Cmd::Outline(r, t, c));
    }

    pub fn circle(&mut self, p: Vec2, radius: f32, c: Color) {
        self.cmds.push(Cmd::Circle(p, radius, c));
    }

    pub fn ring(&mut self, p: Vec2, radius: f32, t: f32, c: Color) {
        self.cmds.push(Cmd::Ring(p, radius, t, c));
    }

    pub fn line(&mut self, a: Vec2, b: Vec2, t: f32, c: Color) {
        self.cmds.push(Cmd::Line(a, b, t, c));
    }

    pub fn tri(&mut self, a: Vec2, b: Vec2, c: Vec2, col: Color) {
        self.cmds.push(Cmd::Tri(a, b, c, col));
    }

    pub fn clip(&mut self, r: R) {
        self.cmds.push(Cmd::Clip(r));
    }

    pub fn unclip(&mut self) {
        self.cmds.push(Cmd::Unclip);
    }

    /// Text with its top-left at `(x, y)`.
    pub fn text(&mut self, s: impl Into<String>, x: f32, y: f32, size: f32, c: Color) {
        self.cmds
            .push(Cmd::Text(s.into(), Vec2::new(x, y + size * 0.78), size, c));
    }

    pub fn text_center(&mut self, s: &str, cx: f32, y: f32, size: f32, c: Color) {
        let w = text_width(s, size);
        self.text(s, cx - w * 0.5, y, size, c);
    }

    pub fn text_right(&mut self, s: &str, rx: f32, y: f32, size: f32, c: Color) {
        let w = text_width(s, size);
        self.text(s, rx - w, y, size, c);
    }

    /// Wrapped text; returns the height used.
    #[allow(clippy::too_many_arguments)]
    pub fn paragraph(
        &mut self,
        s: &str,
        x: f32,
        y: f32,
        w: f32,
        size: f32,
        lh: f32,
        c: Color,
    ) -> f32 {
        let lines = wrap(s, size, w);
        for (i, l) in lines.iter().enumerate() {
            self.text(l.clone(), x, y + i as f32 * size * lh, size, c);
        }
        lines.len() as f32 * size * lh
    }

    /// A panel: filled, with a 1px border and an optional glow edge.
    pub fn panel(&mut self, r: R, fill: Color, border: Color) {
        self.rect(r, fill);
        self.outline(r, 1.0, border);
    }

    /// A horizontal bar filled to `t` (0–1).
    pub fn bar(&mut self, r: R, t: f32, back: Color, fill: Color) {
        self.rect(r, back);
        let t = t.clamp(0.0, 1.0);
        if t > 0.0 {
            self.rect(R::new(r.x, r.y, r.w * t, r.h), fill);
        }
    }

    // ── Replay ─────────────────────────────────────────────────

    pub fn replay(&self, gfx: &mut dyn RenderingServer, view: &View, shake: Vec2) {
        let s = view.scale;
        let shift = shake * s;
        for cmd in &self.cmds {
            match cmd {
                Cmd::Rect(r, c) => gfx.draw_rect(moved(view.rect(*r), shift), *c),
                Cmd::Outline(r, t, c) => {
                    gfx.draw_rect_outline(moved(view.rect(*r), shift), (t * s).max(1.0), *c)
                }
                Cmd::Circle(p, radius, c) => gfx.draw_circle(view.pt(*p) + shift, radius * s, *c),
                Cmd::Ring(p, radius, t, c) => {
                    gfx.draw_circle_outline(view.pt(*p) + shift, radius * s, (t * s).max(1.0), *c)
                }
                Cmd::Line(a, b, t, c) => gfx.draw_line(
                    view.pt(*a) + shift,
                    view.pt(*b) + shift,
                    (t * s).max(1.0),
                    *c,
                ),
                Cmd::Tri(a, b, c, col) => gfx.draw_triangle(
                    view.pt(*a) + shift,
                    view.pt(*b) + shift,
                    view.pt(*c) + shift,
                    *col,
                ),
                Cmd::Text(t, p, size, c) => {
                    gfx.draw_text(t, view.pt(*p) + shift, (size * s).round().max(1.0), *c)
                }
                Cmd::Clip(r) => gfx.push_clip_rect(view.rect(*r)),
                Cmd::Unclip => gfx.pop_clip_rect(),
            }
        }
    }
}

fn moved(r: R, by: Vec2) -> R {
    R::new(r.x + by.x, r.y + by.y, r.w, r.h)
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> R {
    R::new(x, y, w, h)
}

/// `a` → `b` by `t`.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_on_words() {
        let lines = wrap("the quick brown fox jumps", 10.0, 10.0 * GLYPH * 10.0);
        assert_eq!(lines, vec!["the quick", "brown fox", "jumps"]);
        assert_eq!(wrap("a\nb", 10.0, 100.0), vec!["a", "b"]);
    }

    #[test]
    fn view_maps_both_ways() {
        let v = View::fit(Vec2::new(2560.0, 1800.0));
        assert_eq!(v.scale, 2.0);
        let p = Vec2::new(100.0, 50.0);
        assert!((v.to_design(v.pt(p)) - p).length() < 1e-4);
    }

    #[test]
    fn clicks_are_used_once() {
        let mut ui = Ui::default();
        ui.begin(
            Pointer {
                pos: Vec2::new(5.0, 5.0),
                pressed: true,
                ..Pointer::default()
            },
            0.0,
        );
        let r = rect(0.0, 0.0, 10.0, 10.0);
        assert!(ui.click(r));
        assert!(!ui.click(r));
    }
}
