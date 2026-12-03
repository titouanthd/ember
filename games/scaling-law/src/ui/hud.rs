//! The game screen: top bar, shop on the left, the mind and the run in
//! the middle, products / research / policies / log on the right, and
//! the news ticker along the bottom.

use ember::prelude::*;
use ember_core::math::Rect as R;

use super::draw::{Ui, rect, text_width};
use super::fx::Fx;
use super::{mind, theme};
use crate::audio::Sfx;
use crate::format as f;
use crate::sim::content::{self, Boost};
use crate::sim::{Game, LogKind, Rates, Shop, story};

pub const TOP: f32 = 64.0;
pub const LEFT: R = R {
    x: 16.0,
    y: 76.0,
    w: 400.0,
    h: 684.0,
};
pub const CENTER: R = R {
    x: 428.0,
    y: 76.0,
    w: 424.0,
    h: 684.0,
};
pub const RIGHT: R = R {
    x: 864.0,
    y: 76.0,
    w: 400.0,
    h: 684.0,
};
pub const MIND: R = R {
    x: 428.0,
    y: 76.0,
    w: 424.0,
    h: 300.0,
};
const TAB_H: f32 = 34.0;
const CARD_GAP: f32 = 8.0;

/// Per-screen UI state that is not saved.
#[derive(Default)]
pub struct Panels {
    pub left_tab: usize,
    pub right_tab: usize,
    pub scroll: [f32; 2],
    /// The card held down, and for how long (hold to buy repeatedly).
    pub hold: Option<(u32, f32)>,
    pub ticker_idx: usize,
    pub ticker_x: f32,
    pub dragging_slider: bool,
}

pub struct Ctx<'a> {
    pub ui: &'a mut Ui,
    pub game: &'a mut Game,
    pub p: &'a mut Panels,
    pub fx: &'a mut Fx,
    pub sfx: &'a mut Vec<Sfx>,
    pub dt: f32,
    pub rates: Rates,
}

pub fn draw(c: &mut Ctx) {
    top_bar(c);
    left_panel(c);
    center(c);
    right_panel(c);
    ticker(c);
}

// ─── Top bar ───────────────────────────────────────────────────────

fn top_bar(c: &mut Ctx) {
    let ui = &mut *c.ui;
    let g = &*c.game;
    let r = &c.rates;
    let era = g.era();
    let accent = theme::era(era);
    ui.rect(rect(0.0, 0.0, 1280.0, TOP), theme::PANEL);
    ui.line(
        Vec2::new(0.0, TOP),
        Vec2::new(1280.0, TOP),
        1.0,
        accent.with_alpha(0.5),
    );
    ui.text(g.company.to_uppercase(), 18.0, 10.0, 17.0, theme::TEXT);
    ui.text(content::ERAS[era].name, 18.0, 34.0, 13.0, accent);
    ui.text(
        f::duration(g.time),
        18.0 + text_width(content::ERAS[era].name, 13.0) + 12.0,
        34.0,
        13.0,
        theme::FAINT,
    );

    let pop = c.fx.money_pop.value();
    let mut x = 300.0;
    let mut pill =
        |ui: &mut Ui, label: &str, value: String, rate: String, color: Color, w: f32, big: f32| {
            ui.text(label, x, 9.0, 11.0, theme::DIM);
            ui.text(value, x, 24.0, 18.0 + big, color);
            ui.text(rate, x, 46.0, 11.0, theme::FAINT);
            x += w;
        };
    pill(
        ui,
        "MONEY",
        f::money(g.money),
        format!("+{}/s", f::money(r.revenue)),
        theme::MONEY,
        170.0,
        pop * 4.0,
    );
    let power_note = if r.power_ratio < 0.999 {
        format!("power {:.0}% ⚠", r.power_ratio * 100.0)
    } else {
        format!(
            "{:.0}% training",
            if g.training.is_some() {
                g.train_share * 100.0
            } else {
                0.0
            }
        )
    };
    pill(
        ui,
        "COMPUTE",
        f::flops(r.compute),
        power_note,
        if r.power_ratio < 0.999 {
            theme::BAD
        } else {
            theme::COMPUTE
        },
        200.0,
        0.0,
    );
    pill(
        ui,
        "DATA",
        f::tokens(g.data),
        format!("+{}/s", f::tokens(r.data)),
        theme::DATA,
        170.0,
        0.0,
    );
    if g.generation >= 1 {
        pill(
            ui,
            "RESEARCH",
            format!("{} RP", f::short(g.rp)),
            format!("+{}/s", f::short(r.research)),
            theme::RESEARCH,
            150.0,
            0.0,
        );
    }
    if g.generation >= 2 {
        pill(
            ui,
            "SAFETY",
            format!("{} SP", f::short(g.safety)),
            format!("+{}/s", f::short(r.safety)),
            theme::SAFETY,
            150.0,
            0.0,
        );
    }
}

// ─── Shared widgets ────────────────────────────────────────────────

fn tabs(ui: &mut Ui, area: R, labels: &[(&str, bool)], current: &mut usize, accent: Color) -> bool {
    let shown: Vec<usize> = (0..labels.len()).filter(|&i| labels[i].1).collect();
    if !shown.contains(current) {
        *current = shown[0];
    }
    let w = area.w / shown.len() as f32;
    let mut changed = false;
    for (k, &i) in shown.iter().enumerate() {
        let r = rect(area.x + k as f32 * w, area.y, w, TAB_H);
        let on = *current == i;
        let hover = ui.hover(r);
        ui.rect(
            r,
            if on {
                theme::PANEL_HI
            } else if hover {
                theme::CARD_HOVER
            } else {
                theme::PANEL
            },
        );
        if on {
            ui.rect(rect(r.x, r.y + r.h - 2.0, r.w, 2.0), accent);
        }
        ui.text_center(
            labels[i].0,
            r.x + r.w * 0.5,
            r.y + 10.0,
            13.0,
            if on { theme::TEXT } else { theme::DIM },
        );
        if ui.click(r) {
            *current = i;
            changed = true;
        }
    }
    changed
}

/// A scrolling list: returns the inner rect; the caller draws rows at
/// `y - scroll`. Wheel over it scrolls.
fn list_area(ui: &mut Ui, area: R, scroll: &mut f32, content_h: f32) -> R {
    let inner = rect(area.x, area.y + TAB_H + 6.0, area.w, area.h - TAB_H - 6.0);
    let max = (content_h - inner.h).max(0.0);
    if ui.hover(inner) && ui.pointer.wheel != 0.0 {
        *scroll -= ui.pointer.wheel * 40.0;
    }
    *scroll = scroll.clamp(0.0, max);
    if max > 0.0 {
        let bar_h = inner.h * inner.h / content_h;
        let y = inner.y + (inner.h - bar_h) * (*scroll / max);
        ui.rect(rect(inner.x + inner.w - 3.0, y, 3.0, bar_h), theme::BORDER);
    }
    inner
}

/// A card that can be clicked or held. Returns how many times it
/// fires this frame (hold repeats).
fn card(ui: &mut Ui, p: &mut Panels, dt: f32, id: u32, r: R, ready: bool, accent: Color) -> u32 {
    let hover = ui.hover(r);
    ui.rect(
        r,
        if hover {
            theme::CARD_HOVER
        } else {
            theme::CARD
        },
    );
    ui.outline(
        r,
        1.0,
        if ready {
            accent.with_alpha(0.55)
        } else {
            theme::BORDER
        },
    );
    if ready {
        ui.rect(rect(r.x, r.y, 3.0, r.h), accent);
    }
    let mut fires = 0;
    if ui.click(r) {
        fires = 1;
        p.hold = Some((id, 0.0));
    } else if let Some((hid, t)) = p.hold
        && hid == id
        && ui.pointer.down
        && hover
    {
        let t2 = t + dt;
        // After 0.4 s held, repeat every 0.07 s.
        let before = ((t - 0.4) / 0.07).floor().max(-1.0);
        let after = ((t2 - 0.4) / 0.07).floor().max(-1.0);
        if after > before {
            fires = (after - before) as u32;
        }
        p.hold = Some((id, t2));
    }
    if !ui.pointer.down && p.hold.is_some_and(|(h, _)| h == id) {
        p.hold = None;
    }
    fires
}

fn cost_tag(ui: &mut Ui, r: R, text: &str, affordable: bool) {
    let color = if affordable {
        theme::MONEY
    } else {
        theme::BAD.with_alpha(0.75)
    };
    ui.text_right(text, r.x + r.w - 12.0, r.y + r.h - 22.0, 14.0, color);
}

// ─── Left: the shop ────────────────────────────────────────────────

const SHOP_TABS: [(&str, Shop); 4] = [
    ("Compute", Shop::Hardware),
    ("Data", Shop::Data),
    ("Power", Shop::Power),
    ("Team", Shop::Staff),
];

fn shop_output(shop: Shop, i: usize, amount: f64) -> String {
    match shop {
        Shop::Hardware => f::flops(amount),
        Shop::Data => format!("{}/s", f::tokens(amount)),
        Shop::Power => f::watts(amount),
        Shop::Staff if i >= content::FIRST_SAFETY_STAFF => format!("{} SP/s", f::short(amount)),
        Shop::Staff => format!("{} RP/s", f::short(amount)),
    }
}

fn left_panel(c: &mut Ctx) {
    let g_era = c.game.era();
    let accent = theme::era(g_era);
    let gen_ = c.game.generation;
    let labels = [
        ("Compute", true),
        ("Data", true),
        ("Power", gen_ >= content::POWER[0].unlock_gen),
        ("Team", gen_ >= content::STAFF[0].unlock_gen),
    ];
    c.ui.panel(LEFT, theme::PANEL, theme::BORDER);
    if tabs(c.ui, LEFT, &labels, &mut c.p.left_tab, accent) {
        c.p.scroll[0] = 0.0;
    }
    let shop = SHOP_TABS[c.p.left_tab].1;
    let table = shop.table();
    let visible: Vec<usize> = (0..table.len())
        .filter(|&i| c.game.is_unlocked(shop, i))
        .collect();
    let teaser = (0..table.len()).find(|&i| !c.game.is_unlocked(shop, i));
    let card_h = 70.0;
    let header_h = if shop == Shop::Power { 54.0 } else { 0.0 };
    let rows = visible.len() + teaser.is_some() as usize;
    let content_h = header_h + rows as f32 * (card_h + CARD_GAP) + 8.0;
    let mut scroll = c.p.scroll[0];
    let inner = list_area(c.ui, LEFT, &mut scroll, content_h);
    c.p.scroll[0] = scroll;
    c.ui.clip(inner);
    let mut y = inner.y + 4.0 - scroll;
    let x = inner.x + 8.0;
    let w = inner.w - 18.0;

    if shop == Shop::Power {
        let r = &c.rates;
        let ui = &mut *c.ui;
        ui.text(
            format!(
                "Supply {}  ·  Need {}",
                f::watts(r.power_supply),
                f::watts(r.power_need)
            ),
            x,
            y + 2.0,
            13.0,
            theme::POWER,
        );
        let dirty = format!("{:.0}% of your power pollutes", r.dirty * 100.0);
        ui.text(
            dirty,
            x,
            y + 20.0,
            12.0,
            if r.dirty > 0.5 {
                theme::BAD
            } else {
                theme::DIM
            },
        );
        ui.bar(
            rect(x, y + 38.0, w, 6.0),
            (r.power_need / r.power_supply.max(1e-9)) as f32,
            theme::BG_DEEP,
            if r.power_ratio < 1.0 {
                theme::BAD
            } else {
                theme::POWER
            },
        );
        y += header_h;
    }

    for &i in &visible {
        let item = &table[i];
        let r = rect(x, y, w, card_h);
        y += card_h + CARD_GAP;
        if r.y + r.h < inner.y || r.y > inner.y + inner.h {
            continue;
        }
        let affordable = c.game.can_buy(shop, i);
        let id = (c.p.left_tab as u32) * 100 + i as u32;
        let fires = card(c.ui, c.p, c.dt, id, r, affordable, accent);
        let ui = &mut *c.ui;
        let count = c.game.count(shop, i);
        ui.text(item.name, r.x + 12.0, r.y + 8.0, 15.0, theme::TEXT);
        ui.text_right(
            &count.to_string(),
            r.x + r.w - 12.0,
            r.y + 6.0,
            20.0,
            if count > 0 { theme::TEXT } else { theme::FAINT },
        );
        ui.text(item.blurb, r.x + 12.0, r.y + 28.0, 11.0, theme::DIM);
        let each = shop_output(shop, i, item.output);
        let mut info = format!("+{each} each");
        if shop == Shop::Hardware && item.energy > 0.0 {
            info.push_str(&format!(" · {}", f::watts(item.energy)));
        }
        if shop == Shop::Power && item.energy > 0.0 {
            info.push_str(&format!(" · {:.0}% dirty", item.energy * 100.0));
        }
        if shop == Shop::Power && item.energy == 0.0 {
            info.push_str(" · clean");
        }
        ui.text(info, r.x + 12.0, r.y + 48.0, 12.0, theme::FAINT);
        cost_tag(ui, r, &f::money(c.game.cost(shop, i)), affordable);
        for _ in 0..fires {
            if c.game.buy(shop, i) {
                c.sfx.push(Sfx::Buy);
                c.fx.pop_money();
                c.fx.float(
                    Vec2::new(r.x + r.w - 60.0, r.y + 10.0),
                    format!("+1 {}", short_name(item.name)),
                    accent,
                    13.0,
                );
            } else {
                if fires == 1 && c.p.hold.is_some_and(|(_, t)| t == 0.0) {
                    c.sfx.push(Sfx::Deny);
                }
                break;
            }
        }
    }
    if let Some(i) = teaser {
        let r = rect(x, y, w, card_h);
        let ui = &mut *c.ui;
        ui.rect(r, theme::BG_DEEP);
        ui.outline(r, 1.0, theme::BORDER);
        ui.text("? ? ?", r.x + 12.0, r.y + 10.0, 15.0, theme::FAINT);
        let need = table[i].unlock_gen;
        let msg = if need >= 1 && need <= content::MODELS.len() {
            format!(
                "Unlocks with Gen {} · {}",
                need,
                content::MODELS[need - 1].name
            )
        } else {
            "Needs research".to_string()
        };
        let msg = if shop == Shop::Power && i == 4 && c.game.generation >= need {
            "Needs research: Fusion design".to_string()
        } else {
            msg
        };
        ui.text(msg, r.x + 12.0, r.y + 36.0, 12.0, theme::FAINT);
    }
    c.ui.unclip();
}

fn short_name(name: &str) -> &str {
    name.split(' ').next_back().unwrap_or(name)
}

// ─── Centre: the mind and the run ──────────────────────────────────

fn center(c: &mut Ctx) {
    let flash = c.fx.flash.value();
    mind::draw(c.ui, MIND, c.game, &c.rates, flash);
    let g = &*c.game;
    let era_c = theme::era(g.era());
    let x = CENTER.x;
    let w = CENTER.w;
    let mut y = MIND.y + MIND.h + 10.0;

    // Model header.
    {
        let ui = &mut *c.ui;
        let (name, tag) = if g.generation == 0 {
            (
                "No model yet".to_string(),
                "Train your first network.".to_string(),
            )
        } else {
            let m = &content::MODELS[g.generation - 1];
            (
                format!("GEN {} · {}", g.generation, m.name.to_uppercase()),
                m.tagline.to_string(),
            )
        };
        ui.text(name, x, y, 18.0, era_c);
        ui.text(tag, x, y + 24.0, 12.0, theme::DIM);
    }
    y += 46.0;

    // Training panel.
    let panel = rect(x, y, w, 132.0);
    c.ui.panel(panel, theme::PANEL, theme::BORDER);
    let ix = x + 14.0;
    let iw = w - 28.0;
    if let Some(t) = c.game.training.clone() {
        let m = &content::MODELS[t.model];
        let frac = (t.progress / t.needed) as f32;
        let eta = if c.rates.train_compute > 0.0 {
            f::duration((t.needed - t.progress) / c.rates.train_compute)
        } else {
            "∞".into()
        };
        let ui = &mut *c.ui;
        ui.text(
            format!("Training {}", m.name),
            ix,
            y + 12.0,
            15.0,
            theme::TEXT,
        );
        ui.text_right(
            &format!("{:.1}% · ETA {eta}", frac * 100.0),
            ix + iw,
            y + 13.0,
            13.0,
            theme::DIM,
        );
        let bar = rect(ix, y + 36.0, iw, 14.0);
        ui.bar(bar, frac, theme::BG_DEEP, era_c);
        // Shimmer.
        let sx = bar.x + ((ui.time * 0.6) % 1.0) * bar.w * frac;
        ui.rect(
            rect(sx, bar.y, 18.0f32.min(bar.w * frac), bar.h),
            Color::WHITE.with_alpha(0.15),
        );
        ui.text(
            format!("{} / {}", f::flop(t.progress), f::flop(t.needed)),
            ix,
            y + 54.0,
            11.0,
            theme::FAINT,
        );

        // The big button.
        let squash = c.fx.press.value() * 3.0;
        let b = rect(
            ix + squash,
            y + 74.0 + squash,
            iw - squash * 2.0,
            46.0 - squash * 2.0,
        );
        let hover = ui.hover(b);
        ui.rect(
            b,
            if hover {
                era_c.with_alpha(0.32)
            } else {
                era_c.with_alpha(0.2)
            },
        );
        ui.outline(b, 1.5, era_c);
        ui.text_center(
            "GRADIENT STEP",
            b.x + b.w * 0.5,
            b.y + 9.0,
            17.0,
            theme::TEXT,
        );
        let power = c.game.click_power();
        ui.text_center(
            &format!("+{} per click · Space", f::flop(power)),
            b.x + b.w * 0.5,
            b.y + 29.0,
            11.0,
            theme::DIM,
        );
        if ui.click(b) {
            step(c, Vec2::new(b.x + b.w * 0.5, b.y));
        }
    } else if let Some(next) = c.game.next_model() {
        let m = &content::MODELS[next];
        let can = c.game.can_start_training();
        let data_ok = c.game.data >= m.data;
        let money_ok = c.game.money >= m.cost;
        let ui = &mut *c.ui;
        ui.text(
            format!("Next: Gen {} · {}", next + 1, m.name),
            ix,
            y + 12.0,
            15.0,
            theme::TEXT,
        );
        ui.text(
            format!("needs {}", f::flop(c.game.run_flop(next))),
            ix,
            y + 32.0,
            12.0,
            theme::DIM,
        );
        let d = format!(
            "Data {} / {}",
            f::tokens(c.game.data.min(m.data)),
            f::tokens(m.data)
        );
        ui.text(
            d,
            ix,
            y + 50.0,
            12.0,
            if data_ok { theme::GOOD } else { theme::DATA },
        );
        let mo = format!("Cost {}", f::money(m.cost));
        ui.text_right(
            &mo,
            ix + iw,
            y + 50.0,
            12.0,
            if money_ok { theme::GOOD } else { theme::BAD },
        );
        ui.bar(
            rect(ix, y + 66.0, iw, 4.0),
            (c.game.data / m.data) as f32,
            theme::BG_DEEP,
            theme::DATA,
        );
        let b = rect(ix, y + 76.0, iw, 46.0);
        let hover = ui.hover(b);
        let pulse = if can {
            (ui.time * 4.0).sin() * 0.5 + 0.5
        } else {
            0.0
        };
        ui.rect(
            b,
            if can {
                era_c.with_alpha(0.18 + 0.14 * pulse + if hover { 0.1 } else { 0.0 })
            } else {
                theme::BG_DEEP
            },
        );
        ui.outline(b, 1.5, if can { era_c } else { theme::BORDER });
        ui.text_center(
            "START TRAINING",
            b.x + b.w * 0.5,
            b.y + 9.0,
            17.0,
            if can { theme::TEXT } else { theme::FAINT },
        );
        let why = if can {
            "Space".to_string()
        } else if !data_ok {
            let need = m.data - c.game.data;
            if c.rates.data > 0.0 {
                format!("waiting for data · {}", f::duration(need / c.rates.data))
            } else {
                "buy a data source".into()
            }
        } else {
            "not enough money".into()
        };
        ui.text_center(&why, b.x + b.w * 0.5, b.y + 29.0, 11.0, theme::DIM);
        if ui.click(b) {
            start(c);
        }
    } else {
        c.ui.text_center(
            "Nothing left to train.",
            x + w * 0.5,
            y + 56.0,
            15.0,
            theme::DIM,
        );
    }
    y += 132.0 + 10.0;

    // Training / serving slider.
    slider(c, rect(x, y, w, 46.0));
    y += 56.0;

    // Meters.
    meters(c, rect(x, y, w, CENTER.y + CENTER.h - y));
}

pub fn step(c: &mut Ctx, at: Vec2) {
    let added = c.game.gradient_step();
    if added > 0.0 {
        c.sfx.push(Sfx::Tick);
        c.fx.press();
        c.fx.float(
            at,
            format!("+{}", f::flop(added)),
            theme::era(c.game.era()),
            13.0,
        );
        c.fx.burst(
            at + Vec2::new(0.0, 20.0),
            theme::era(c.game.era()),
            4,
            140.0,
        );
    }
}

pub fn start(c: &mut Ctx) {
    if c.game.start_training() {
        c.sfx.push(Sfx::Buy);
        c.fx.ring(MIND.center(), theme::era(c.game.era()), 160.0, 0.8);
    } else {
        c.sfx.push(Sfx::Deny);
    }
}

fn slider(c: &mut Ctx, area: R) {
    let ui = &mut *c.ui;
    let g = &mut *c.game;
    let training = g.training.is_some();
    let track = rect(area.x + 70.0, area.y + 22.0, area.w - 140.0, 6.0);
    ui.text(
        "TRAIN",
        area.x,
        area.y + 17.0,
        12.0,
        if training {
            theme::COMPUTE
        } else {
            theme::FAINT
        },
    );
    ui.text_right("SERVE", area.x + area.w, area.y + 17.0, 12.0, theme::MONEY);
    let share = g.train_share as f32;
    // Left part = training share.
    ui.rect(track, theme::MONEY.with_alpha(0.35));
    ui.rect(
        rect(track.x, track.y, track.w * share, track.h),
        theme::COMPUTE.with_alpha(0.7),
    );
    let knob = Vec2::new(track.x + track.w * share, track.y + 3.0);
    let grab = rect(track.x - 10.0, area.y + 6.0, track.w + 20.0, 36.0);
    if ui.click(grab) {
        c.p.dragging_slider = true;
    }
    if !ui.pointer.down {
        c.p.dragging_slider = false;
    }
    if c.p.dragging_slider {
        let t = ((ui.pointer.pos.x - track.x) / track.w).clamp(0.0, 1.0);
        g.train_share = ((t * 20.0).round() / 20.0) as f64;
    }
    ui.circle(knob, 9.0, theme::TEXT);
    ui.circle(knob, 5.0, theme::COMPUTE);
    let note = if training {
        format!(
            "{:.0}% of compute trains · products served {:.0}%",
            share * 100.0,
            c.rates.service * 100.0
        )
    } else {
        format!(
            "idle run: all compute serves · products served {:.0}%",
            c.rates.service * 100.0
        )
    };
    ui.text_center(
        &note,
        area.x + area.w * 0.5,
        area.y + 34.0,
        11.0,
        if c.rates.service < 0.9 {
            theme::BAD
        } else {
            theme::DIM
        },
    );
}

fn meters(c: &mut Ctx, area: R) {
    let ui = &mut *c.ui;
    let g = &*c.game;
    let a = g.alignment();
    let rows: [(&str, f64, String, Color); 3] = [
        (
            "ALIGNMENT",
            a,
            if g.generation == 0 {
                "nothing to align yet".into()
            } else if a >= 70.0 {
                "its goals look like ours".into()
            } else if a >= 45.0 {
                "it mostly does what we mean".into()
            } else {
                "we do not know what it wants".into()
            },
            theme::alignment(a),
        ),
        (
            "PUBLIC TRUST",
            g.trust,
            if g.trust < 18.0 {
                "governments are circling".into()
            } else if g.trust < 40.0 {
                "people are afraid of you".into()
            } else if g.trust < 70.0 {
                "people are watching".into()
            } else {
                "people believe in you".into()
            },
            theme::meter(g.trust),
        ),
        (
            "PLANET",
            g.planet,
            if c.rates.planet < -0.0005 {
                format!("falling {:.2}/min", -c.rates.planet * 60.0)
            } else if c.rates.planet > 0.0005 {
                format!("healing {:.2}/min", c.rates.planet * 60.0)
            } else {
                "stable".into()
            },
            theme::meter(g.planet),
        ),
    ];
    let row_h = (area.h / 3.0).min(48.0);
    for (k, (label, v, note, color)) in rows.iter().enumerate() {
        let y = area.y + k as f32 * row_h;
        ui.text(*label, area.x, y, 12.0, theme::DIM);
        ui.text_right(
            &format!("{:.0}%", v),
            area.x + area.w,
            y - 2.0,
            15.0,
            *color,
        );
        let bar = rect(area.x, y + 18.0, area.w, 8.0);
        ui.bar(bar, (*v / 100.0) as f32, theme::BG_DEEP, *color);
        // Danger marks.
        if k == 0 {
            for mark in [45.0, 70.0] {
                let mx = bar.x + bar.w * mark / 100.0;
                ui.line(
                    Vec2::new(mx, bar.y - 2.0),
                    Vec2::new(mx, bar.y + bar.h + 2.0),
                    1.0,
                    theme::TEXT.with_alpha(0.35),
                );
            }
        }
        if k == 2 {
            let mx = bar.x + bar.w * 0.4;
            ui.line(
                Vec2::new(mx, bar.y - 2.0),
                Vec2::new(mx, bar.y + bar.h + 2.0),
                1.0,
                theme::BAD.with_alpha(0.6),
            );
        }
        ui.text(note.clone(), area.x, y + 29.0, 11.0, theme::FAINT);
    }
}

// ─── Right: products, research, policies, log ──────────────────────

fn right_panel(c: &mut Ctx) {
    let accent = theme::era(c.game.era());
    let g = &*c.game;
    let labels = [
        ("Products", g.generation >= 1),
        ("Research", g.generation >= 1),
        ("Policies", g.generation >= content::POLICIES[0].unlock_gen),
        ("Log", true),
    ];
    c.ui.panel(RIGHT, theme::PANEL, theme::BORDER);
    if tabs(c.ui, RIGHT, &labels, &mut c.p.right_tab, accent) {
        c.p.scroll[1] = 0.0;
    }
    match c.p.right_tab {
        0 => products(c, accent),
        1 => research(c, accent),
        2 => policies(c, accent),
        _ => log(c),
    }
}

fn products(c: &mut Ctx, accent: Color) {
    let n = content::PRODUCTS.len();
    let shown: Vec<usize> = (0..n)
        .filter(|&i| c.game.generation >= content::PRODUCTS[i].unlock_gen)
        .collect();
    let teaser = (0..n).find(|&i| c.game.generation < content::PRODUCTS[i].unlock_gen);
    let card_h = 84.0;
    let content_h = (shown.len() + teaser.is_some() as usize) as f32 * (card_h + CARD_GAP) + 8.0;
    let mut scroll = c.p.scroll[1];
    let inner = list_area(c.ui, RIGHT, &mut scroll, content_h);
    c.p.scroll[1] = scroll;
    c.ui.clip(inner);
    let x = inner.x + 8.0;
    let w = inner.w - 18.0;
    let mut y = inner.y + 4.0 - scroll;
    let m = c.game.mults();
    for &i in &shown {
        let p = &content::PRODUCTS[i];
        let r = rect(x, y, w, card_h);
        y += card_h + CARD_GAP;
        let level = c.game.products[i];
        let unlocked = c.game.product_unlocked(i);
        let ready = c.game.can_upgrade_product(i);
        let fires = if unlocked {
            card(c.ui, c.p, c.dt, 1000 + i as u32, r, ready, accent)
        } else {
            c.ui.rect(r, theme::BG_DEEP);
            c.ui.outline(r, 1.0, theme::BORDER);
            0
        };
        let ui = &mut *c.ui;
        ui.text(
            p.name,
            r.x + 12.0,
            r.y + 8.0,
            15.0,
            if unlocked { theme::TEXT } else { theme::FAINT },
        );
        let lv = if level == 0 {
            "not launched".to_string()
        } else {
            format!("Lv {level}")
        };
        ui.text_right(
            &lv,
            r.x + r.w - 12.0,
            r.y + 9.0,
            13.0,
            if level > 0 { accent } else { theme::FAINT },
        );
        ui.text(p.blurb, r.x + 12.0, r.y + 28.0, 11.0, theme::DIM);
        let newer = c.game.generation.saturating_sub(p.unlock_gen) as i32;
        let per = p.revenue * 1.5f64.powi(newer) * m.revenue;
        ui.text(
            format!("+{}/s per level", f::money(per)),
            r.x + 12.0,
            r.y + 46.0,
            12.0,
            theme::MONEY.with_alpha(0.8),
        );
        ui.text(
            format!("needs {}", f::flops(p.compute / m.inference)),
            r.x + 12.0,
            r.y + 62.0,
            11.0,
            theme::FAINT,
        );
        if p.trust < 0.0 {
            ui.text_right("trust −", r.x + r.w - 12.0, r.y + 46.0, 11.0, theme::BAD);
        }
        if unlocked {
            let label = if level == 0 {
                format!("Launch {}", f::money(c.game.product_cost(i)))
            } else {
                format!("Upgrade {}", f::money(c.game.product_cost(i)))
            };
            cost_tag(ui, r, &label, ready);
        } else {
            ui.text_right(
                "needs a contract",
                r.x + r.w - 12.0,
                r.y + r.h - 22.0,
                12.0,
                theme::FAINT,
            );
        }
        for _ in 0..fires {
            if c.game.upgrade_product(i) {
                c.sfx.push(Sfx::Buy);
                c.fx.pop_money();
                c.fx.float(
                    Vec2::new(r.x + r.w - 70.0, r.y + 12.0),
                    format!("Lv {}", c.game.products[i]),
                    theme::MONEY,
                    14.0,
                );
            } else {
                break;
            }
        }
    }
    if let Some(i) = teaser {
        let r = rect(x, y, w, card_h);
        let ui = &mut *c.ui;
        ui.rect(r, theme::BG_DEEP);
        ui.outline(r, 1.0, theme::BORDER);
        ui.text("? ? ?", r.x + 12.0, r.y + 10.0, 15.0, theme::FAINT);
        let need = content::PRODUCTS[i].unlock_gen;
        ui.text(
            format!(
                "Unlocks with Gen {} · {}",
                need,
                content::MODELS[need - 1].name
            ),
            r.x + 12.0,
            r.y + 36.0,
            12.0,
            theme::FAINT,
        );
    }
    c.ui.unclip();
}

fn boost_text(b: &Boost) -> String {
    match *b {
        Boost::Compute(x) => format!("Compute ×{x}"),
        Boost::TrainEfficiency(x) => format!("Training ×{x}"),
        Boost::Data(x) => format!("Data ×{x}"),
        Boost::Revenue(x) => format!("Revenue ×{x}"),
        Boost::Inference(x) => format!("Serving ×{x}"),
        Boost::Research(x) => format!("Research ×{x}"),
        Boost::Safety(x) => format!("Safety ×{x}"),
        Boost::Click(x) => format!("Clicks ×{x}"),
        Boost::Power(x) => format!("Power use ×{x}"),
        Boost::Risk(x) => format!("RISK ×{x}"),
        Boost::Trust(x) => format!("Trust +{x}"),
        Boost::Flag("fusion") => "Unlocks fusion".into(),
        Boost::Flag("tripwires") => "Escape alarms".into(),
        Boost::Flag("off_switch") => "Real off-switch".into(),
        Boost::Flag("corrigible") => "Correctable".into(),
        Boost::Flag(_) => "Story".into(),
    }
}

fn research(c: &mut Ctx, accent: Color) {
    let n = content::RESEARCH.len();
    let mut order: Vec<usize> = (0..n)
        .filter(|&i| c.game.research_unlocked(i) && !c.game.research[i])
        .collect();
    order.sort_by(|&a, &b| {
        content::RESEARCH[a]
            .cost
            .total_cmp(&content::RESEARCH[b].cost)
    });
    let locked: Vec<usize> = (0..n)
        .filter(|&i| !c.game.research_unlocked(i))
        .take(1)
        .collect();
    let done: Vec<usize> = (0..n).filter(|&i| c.game.research[i]).collect();
    let card_h = 70.0;
    let rows = order.len() + locked.len();
    let content_h = rows as f32 * (card_h + CARD_GAP) + 30.0 + done.len() as f32 * 20.0 + 8.0;
    let mut scroll = c.p.scroll[1];
    let inner = list_area(c.ui, RIGHT, &mut scroll, content_h);
    c.p.scroll[1] = scroll;
    c.ui.clip(inner);
    let x = inner.x + 8.0;
    let w = inner.w - 18.0;
    let mut y = inner.y + 4.0 - scroll;
    for &i in &order {
        let node = &content::RESEARCH[i];
        let r = rect(x, y, w, card_h);
        y += card_h + CARD_GAP;
        let ready = c.game.can_research(i);
        let tint = if node.safety { theme::SAFETY } else { accent };
        let fires = card(c.ui, c.p, c.dt, 2000 + i as u32, r, ready, tint);
        let ui = &mut *c.ui;
        ui.text(node.name, r.x + 12.0, r.y + 8.0, 15.0, theme::TEXT);
        if node.safety {
            ui.text_right("SAFETY", r.x + r.w - 12.0, r.y + 10.0, 11.0, theme::SAFETY);
        }
        ui.text(node.blurb, r.x + 12.0, r.y + 28.0, 11.0, theme::DIM);
        let boosts: Vec<String> = node.boosts.iter().map(boost_text).collect();
        let risky = node.boosts.iter().any(|b| matches!(b, Boost::Risk(_)));
        ui.text(
            boosts.join(" · "),
            r.x + 12.0,
            r.y + 48.0,
            12.0,
            if risky {
                theme::BAD
            } else {
                tint.with_alpha(0.85)
            },
        );
        let cost = format!("{} RP", f::short(node.cost));
        let color = if ready {
            theme::RESEARCH
        } else {
            theme::BAD.with_alpha(0.75)
        };
        ui.text_right(&cost, r.x + r.w - 12.0, r.y + r.h - 22.0, 14.0, color);
        if fires > 0 && c.game.do_research(i) {
            c.sfx.push(Sfx::Buy);
            c.fx.burst(Vec2::new(r.x + r.w * 0.5, r.y + r.h * 0.5), tint, 14, 200.0);
        }
    }
    for &i in &locked {
        let r = rect(x, y, w, card_h);
        y += card_h + CARD_GAP;
        let ui = &mut *c.ui;
        ui.rect(r, theme::BG_DEEP);
        ui.outline(r, 1.0, theme::BORDER);
        ui.text("? ? ?", r.x + 12.0, r.y + 10.0, 15.0, theme::FAINT);
        let need = content::RESEARCH[i].unlock_gen;
        ui.text(
            format!(
                "More with Gen {} · {}",
                need,
                content::MODELS[need - 1].name
            ),
            r.x + 12.0,
            r.y + 36.0,
            12.0,
            theme::FAINT,
        );
    }
    if !done.is_empty() {
        let ui = &mut *c.ui;
        ui.text("DONE", x, y + 6.0, 11.0, theme::FAINT);
        y += 24.0;
        for &i in &done {
            let node = &content::RESEARCH[i];
            let color = if node.safety {
                theme::SAFETY
            } else {
                theme::DIM
            };
            ui.text(
                format!("✓ {}", node.name),
                x + 4.0,
                y,
                12.0,
                color.with_alpha(0.7),
            );
            y += 20.0;
        }
    }
    c.ui.unclip();
}

fn policies(c: &mut Ctx, accent: Color) {
    let shown: Vec<usize> = (0..content::POLICIES.len())
        .filter(|&i| c.game.policy_unlocked(i))
        .collect();
    let card_h = 78.0;
    let content_h = shown.len() as f32 * (card_h + CARD_GAP) + 50.0;
    let mut scroll = c.p.scroll[1];
    let inner = list_area(c.ui, RIGHT, &mut scroll, content_h);
    c.p.scroll[1] = scroll;
    c.ui.clip(inner);
    let x = inner.x + 8.0;
    let w = inner.w - 18.0;
    let mut y = inner.y + 4.0 - scroll;
    c.ui.paragraph(
        "Company rules. Switch them any time; each one costs you something.",
        x,
        y,
        w,
        11.0,
        1.3,
        theme::DIM,
    );
    y += 36.0;
    for &i in &shown {
        let pol = &content::POLICIES[i];
        let r = rect(x, y, w, card_h);
        y += card_h + CARD_GAP;
        let on = c.game.policy(i);
        let fires = card(c.ui, c.p, c.dt, 3000 + i as u32, r, on, accent);
        let ui = &mut *c.ui;
        ui.text(pol.name, r.x + 12.0, r.y + 8.0, 14.0, theme::TEXT);
        // Switch.
        let sw = rect(r.x + r.w - 56.0, r.y + 8.0, 44.0, 20.0);
        ui.rect(
            sw,
            if on {
                accent.with_alpha(0.6)
            } else {
                theme::BG_DEEP
            },
        );
        ui.outline(sw, 1.0, theme::BORDER);
        let knob_x = if on { sw.x + sw.w - 10.0 } else { sw.x + 10.0 };
        ui.circle(
            Vec2::new(knob_x, sw.y + 10.0),
            7.0,
            if on { theme::TEXT } else { theme::DIM },
        );
        ui.paragraph(
            pol.blurb,
            r.x + 12.0,
            r.y + 32.0,
            r.w - 24.0,
            11.0,
            1.35,
            theme::DIM,
        );
        if fires == 1 && c.p.hold.is_some_and(|(_, t)| t == 0.0) && c.game.toggle_policy(i) {
            c.sfx.push(Sfx::Buy);
        }
    }
    c.ui.unclip();
}

fn log(c: &mut Ctx) {
    let entries: Vec<_> = c.game.log.iter().rev().cloned().collect();
    let ui = &mut *c.ui;
    let line_h = 16.0;
    // Pre-wrap to know the height.
    let w = RIGHT.w - 30.0;
    let wrapped: Vec<(String, Vec<String>, Color)> = entries
        .iter()
        .map(|e| {
            let color = match e.kind {
                LogKind::Good => theme::GOOD,
                LogKind::Bad => theme::BAD,
                LogKind::Story => theme::GOLD,
                LogKind::Info => theme::DIM,
            };
            (
                f::duration(e.time),
                super::draw::wrap(&e.text, 12.0, w - 50.0),
                color,
            )
        })
        .collect();
    let content_h: f32 = wrapped
        .iter()
        .map(|(_, l, _)| l.len() as f32 * line_h + 6.0)
        .sum::<f32>()
        + 8.0;
    let mut scroll = c.p.scroll[1];
    let inner = list_area(ui, RIGHT, &mut scroll, content_h);
    c.p.scroll[1] = scroll;
    ui.clip(inner);
    let mut y = inner.y + 6.0 - scroll;
    for (time, lines, color) in wrapped {
        ui.text(time, inner.x + 10.0, y, 11.0, theme::FAINT);
        for l in lines {
            ui.text(l, inner.x + 58.0, y, 12.0, color);
            y += line_h;
        }
        y += 6.0;
    }
    ui.unclip();
}

// ─── Ticker ────────────────────────────────────────────────────────

fn ticker(c: &mut Ctx) {
    let ui = &mut *c.ui;
    let bar = rect(0.0, 768.0, 1280.0, 32.0);
    ui.rect(bar, theme::BG_DEEP);
    ui.line(
        Vec2::new(0.0, bar.y),
        Vec2::new(1280.0, bar.y),
        1.0,
        theme::BORDER,
    );
    let tag = rect(0.0, bar.y, 92.0, bar.h);
    let heads = story::headlines(c.game);
    if heads.is_empty() {
        return;
    }
    let idx = c.p.ticker_idx % heads.len();
    let text = format!("{}  ◆", heads[idx]);
    let tw = text_width(&text, 13.0);
    c.p.ticker_x -= c.dt * 70.0;
    if c.p.ticker_x < -tw {
        c.p.ticker_x = 1280.0;
        c.p.ticker_idx = c.p.ticker_idx.wrapping_add(1 + (c.game.time as usize % 3));
    }
    ui.clip(rect(92.0, bar.y, 1188.0, bar.h));
    ui.text(text, c.p.ticker_x.max(-tw), bar.y + 9.0, 13.0, theme::DIM);
    ui.unclip();
    ui.rect(tag, theme::BAD.with_alpha(0.85));
    ui.text_center("NEWS", tag.x + tag.w * 0.5, bar.y + 9.0, 13.0, theme::TEXT);
}

/// A one-line hint for new players, over the mind.
pub fn hint(game: &Game, rates: &Rates) -> Option<&'static str> {
    if game.generation == 0 && game.training.is_none() {
        return Some("Click START TRAINING. Your laptop is ready.");
    }
    if game.generation == 0 {
        return Some("Click GRADIENT STEP (or press Space) to train faster.");
    }
    if game.generation == 1 && game.products[0] == 0 {
        return Some("Products earn money. Launch the Autocomplete plugin →");
    }
    if game.generation <= 2 && game.hardware[1] == 0 && game.money > 60.0 {
        return Some("← More compute trains faster and serves more users.");
    }
    if game.generation <= 3 && rates.service < 0.6 && game.training.is_some() {
        return Some("Products are starved: slide toward SERVE, or buy compute.");
    }
    None
}
