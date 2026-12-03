//! A bot that plays the game like a reasonable human: it clicks early,
//! buys what pays, trains whenever it can and answers story cards. The
//! balance tests use it to check the run lasts about an hour, and that
//! a careful player and a reckless one end in different places.

use super::content;
use super::state::{Game, Shop};
use super::story;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Funds safety, picks the cautious choice, keeps power clean.
    Careful,
    /// Never funds safety, picks the profitable choice, burns gas.
    Reckless,
}

pub struct Bot {
    pub style: Style,
    /// Manual gradient steps per second while early runs train.
    pub clicks_per_s: f64,
    /// Seconds between two purchasing passes (human reaction time).
    pub think_every: f64,
    /// Final choice to pick (`"release"`, `"shutdown"`, `"share"`).
    pub final_intent: &'static str,
    click_acc: f64,
    think_acc: f64,
}

impl Bot {
    pub fn new(style: Style) -> Self {
        Self {
            style,
            clicks_per_s: 4.0,
            think_every: 2.0,
            final_intent: "release",
            click_acc: 0.0,
            think_acc: 0.0,
        }
    }

    /// Plays `dt` seconds.
    pub fn play(&mut self, game: &mut Game, dt: f64) {
        if game.ending.is_some() {
            return;
        }
        if game.pending.is_some() {
            self.answer(game);
            return;
        }
        // Clicks matter only while runs are small; a human stops then.
        if game.training.is_some() && game.generation < 5 {
            self.click_acc += dt * self.clicks_per_s;
            while self.click_acc >= 1.0 {
                self.click_acc -= 1.0;
                game.gradient_step();
            }
        }
        self.think_acc += dt;
        if self.think_acc >= self.think_every {
            self.think_acc = 0.0;
            self.think(game);
        }
        game.tick(dt);
    }

    fn answer(&self, game: &mut Game) {
        let Some(id) = game.pending.clone() else {
            return;
        };
        let Some(event) = story::story().event(&id) else {
            return;
        };
        let pick = if id == "final" {
            event
                .choices
                .iter()
                .position(|c| c.end.as_deref() == Some(self.final_intent))
                .unwrap_or(0)
        } else {
            // Score each choice by what this style cares about.
            let score = |c: &story::Choice| {
                let e = &c.effects;
                let greed = e.money_s.max(0.0) / 60.0
                    + (e.compute - 1.0).max(0.0) * 10.0
                    + (e.revenue - 1.0).max(0.0) * 10.0
                    + e.rp_s.max(0.0) / 100.0;
                let care = e.trust + e.align * 2.0 + e.safety * 20.0 + e.planet * 2.0;
                match self.style {
                    Style::Careful => care + greed * 0.1,
                    Style::Reckless => greed - care * 0.05,
                }
            };
            (0..event.choices.len())
                .filter(|&i| story::choice_open(game, &event.choices[i]))
                .max_by(|&a, &b| score(&event.choices[a]).total_cmp(&score(&event.choices[b])))
                .unwrap_or(0)
        };
        if !game.choose(pick) {
            game.choose(0);
        }
    }

    fn think(&self, game: &mut Game) {
        game.start_training();
        // Policies.
        let careful = self.style == Style::Careful;
        for i in 0..content::POLICIES.len() {
            if !game.policy_unlocked(i) {
                continue;
            }
            let want = match i {
                content::POLICY_EVALS => careful,
                content::POLICY_USER_DATA => !careful,
                content::POLICY_OFFSETS => careful && game.era() >= 3,
                _ => false,
            };
            if game.policy(i) != want {
                game.toggle_policy(i);
            }
        }
        // Research: everything affordable; the reckless bot skips safety.
        for i in 0..content::RESEARCH.len() {
            if careful || !content::RESEARCH[i].safety {
                game.do_research(i);
            }
        }
        // Spend in a loop until nothing worth buying is affordable.
        for _ in 0..60 {
            if !self.buy_one(game) {
                break;
            }
        }
    }

    /// Buys the most useful affordable thing; `false` if none.
    fn buy_one(&self, game: &mut Game) -> bool {
        let r = game.rates();
        let careful = self.style == Style::Careful;

        // Keep a reserve for the next run's price.
        let reserve = match (game.training.is_some(), game.next_model()) {
            (false, Some(m)) if content::MODELS[m].cost < r.revenue * 120.0 => {
                content::MODELS[m].cost
            }
            _ => 0.0,
        };
        let budget = (game.money - reserve).max(0.0);

        // 1. Power first, when short.
        if r.power_ratio < 1.0 {
            let pick = cheapest_tier(game, Shop::Power, |i| {
                // Careful players skip dirty plants once solar exists;
                // reckless ones never pay for solar.
                let dirty = content::POWER[i].energy > 0.5;
                if careful {
                    !(dirty && game.is_unlocked(Shop::Power, 2))
                } else {
                    i != 2
                }
            });
            if let Some(i) = pick
                && game.cost(Shop::Power, i) <= budget
            {
                return game.buy(Shop::Power, i);
            }
            return false;
        }

        type Act = Box<dyn Fn(&mut Game) -> bool>;
        let mut options: Vec<(f64, f64, Act)> = Vec::new();

        // Products: launch and level up while they are served.
        for i in 0..content::PRODUCTS.len() {
            if game.product_unlocked(i) && (r.service > 0.85 || game.products[i] == 0) {
                let cost = game.product_cost(i);
                options.push((
                    cost * 0.1,
                    cost,
                    Box::new(move |g: &mut Game| g.upgrade_product(i)),
                ));
            }
        }
        // Hardware, data and staff: the two newest tiers of each.
        let upcoming = match &game.training {
            Some(t) => Some(t.model + 1).filter(|&m| m < content::MODELS.len()),
            None => game.next_model(),
        };
        let need_data = upcoming
            .map(|m| content::MODELS[m].data > game.data + r.data * 60.0)
            .unwrap_or(false);
        for shop in [Shop::Hardware, Shop::Data, Shop::Staff] {
            let unlocked: Vec<usize> = (0..shop.table().len())
                .filter(|&i| game.is_unlocked(shop, i))
                .filter(|&i| shop != Shop::Staff || i < content::FIRST_SAFETY_STAFF || careful)
                .collect();
            // The best output per dollar in each group, as a player who
            // reads the cards would pick.
            let best = |group: &[usize]| {
                group.iter().copied().min_by(|&a, &b| {
                    let ca = game.cost(shop, a) / shop.table()[a].output;
                    let cb = game.cost(shop, b) / shop.table()[b].output;
                    ca.total_cmp(&cb)
                })
            };
            let tiers: Vec<usize> = if shop == Shop::Staff {
                let (cap, safe): (Vec<usize>, Vec<usize>) = unlocked
                    .iter()
                    .partition(|&&i| i < content::FIRST_SAFETY_STAFF);
                best(&cap).into_iter().chain(best(&safe)).collect()
            } else {
                best(&unlocked).into_iter().collect()
            };
            for i in tiers {
                let cost = game.cost(shop, i);
                // Hardware is the bottleneck when products are under-served
                // or a run is training; data only when the next run lacks it.
                let compute_starved = r.service < 0.95 || game.training.is_some();
                let weight = match shop {
                    Shop::Hardware if compute_starved => 0.4,
                    Shop::Hardware => 1.5,
                    Shop::Data if need_data => 0.5,
                    Shop::Data => 6.0,
                    Shop::Staff if i >= content::FIRST_SAFETY_STAFF => 2.5,
                    _ => 3.0,
                };
                options.push((
                    cost * weight,
                    cost,
                    Box::new(move |g: &mut Game| g.buy(shop, i)),
                ));
            }
        }
        options.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Like a player: buy the best option that fits, or save up for it
        // when it is less than a minute of income away.
        for (_, cost, act) in options {
            if cost <= budget {
                return act(game);
            }
            if cost <= budget + r.revenue * 60.0 {
                return false;
            }
        }
        false
    }
}

/// Cheapest unlocked item of `shop` that passes `keep`.
fn cheapest_tier(game: &Game, shop: Shop, keep: impl Fn(usize) -> bool) -> Option<usize> {
    (0..shop.table().len())
        .filter(|&i| game.is_unlocked(shop, i) && keep(i))
        .min_by(|&a, &b| {
            let pa = game.cost(shop, a) / shop.table()[a].output;
            let pb = game.cost(shop, b) / shop.table()[b].output;
            pa.total_cmp(&pb)
        })
}

/// Plays a whole run with `bot`, `dt` at a time, for at most
/// `max_seconds`. Returns the game and the time each generation landed.
pub fn play_run(mut bot: Bot, max_seconds: f64, dt: f64) -> (Game, Vec<f64>) {
    let mut game = Game::default();
    let mut landed = Vec::new();
    while game.ending.is_none() && game.time < max_seconds {
        let before = game.generation;
        bot.play(&mut game, dt);
        game.cues.clear();
        if game.generation > before {
            landed.push(game.time);
        }
    }
    (game, landed)
}
