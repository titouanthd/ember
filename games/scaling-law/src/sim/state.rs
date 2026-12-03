//! The run: everything that is saved, and the economy that moves it.
//! Pure: no engine types, so the balance tests can play an hour of
//! game in milliseconds.

use serde::{Deserialize, Serialize};

use super::content::{self, Boost};
use super::story::{self, Effects};

/// Kinds of thing bought by count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shop {
    Hardware,
    Data,
    Power,
    Staff,
}

impl Shop {
    pub const ALL: [Shop; 4] = [Shop::Hardware, Shop::Data, Shop::Power, Shop::Staff];

    pub fn table(self) -> &'static [content::Buyable] {
        match self {
            Shop::Hardware => &content::HARDWARE,
            Shop::Data => &content::DATA_SOURCES,
            Shop::Power => &content::POWER,
            Shop::Staff => &content::STAFF,
        }
    }
}

/// A training run in progress.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Training {
    /// Index into [`content::MODELS`] (generation − 1).
    pub model: usize,
    pub progress: f64,
    pub needed: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogKind {
    Info,
    Good,
    Bad,
    Story,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LogEntry {
    pub time: f64,
    pub text: String,
    pub kind: LogKind,
}

/// Something the UI should celebrate this frame (drained by the app).
#[derive(Debug, Clone, PartialEq)]
pub enum Cue {
    ModelDeployed(usize),
    EraBegins(usize),
    EventOpened,
    Bought,
    Warning(String),
}

pub const SAVE_VERSION: u32 = 1;

/// Seconds between two story events (unless one is urgent).
pub const EVENT_GAP: f64 = 32.0;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Game {
    pub version: u32,
    pub company: String,
    /// Seconds of play (simulated).
    pub time: f64,
    pub money: f64,
    pub total_money: f64,
    pub data: f64,
    pub rp: f64,
    pub safety: f64,
    /// Flat alignment points from story choices.
    pub align_bonus: f64,
    pub trust: f64,
    pub planet: f64,
    /// Deployed generation; 0 = nothing trained yet.
    pub generation: usize,
    pub training: Option<Training>,
    /// Share of compute sent to training while a run is on (0–1).
    pub train_share: f64,
    pub hardware: Vec<u32>,
    pub sources: Vec<u32>,
    pub power: Vec<u32>,
    pub staff: Vec<u32>,
    pub products: Vec<u32>,
    pub research: Vec<bool>,
    pub policies: Vec<bool>,
    pub flags: Vec<String>,
    pub seen: Vec<String>,
    /// The story event waiting for a choice.
    pub pending: Option<String>,
    pub event_cooldown: f64,
    pub story_compute: f64,
    pub story_revenue: f64,
    pub log: Vec<LogEntry>,
    pub ending: Option<String>,
    pub clicks: u64,
    pub low_trust_time: f64,
    /// The last era whose title card was shown.
    pub era_shown: usize,
    #[serde(skip)]
    pub cues: Vec<Cue>,
}

impl Default for Game {
    fn default() -> Self {
        let mut hardware = vec![0; content::HARDWARE.len()];
        hardware[0] = 1;
        let mut sources = vec![0; content::DATA_SOURCES.len()];
        sources[0] = 1;
        Self {
            version: SAVE_VERSION,
            company: "Nullpoint Labs".into(),
            time: 0.0,
            money: 20.0,
            total_money: 20.0,
            data: 0.0,
            rp: 0.0,
            safety: 0.0,
            align_bonus: 0.0,
            trust: 50.0,
            planet: 100.0,
            generation: 0,
            training: None,
            train_share: 0.6,
            hardware,
            sources,
            power: vec![0; content::POWER.len()],
            staff: vec![0; content::STAFF.len()],
            products: vec![0; content::PRODUCTS.len()],
            research: vec![false; content::RESEARCH.len()],
            policies: vec![false; content::POLICIES.len()],
            flags: Vec::new(),
            seen: Vec::new(),
            pending: None,
            event_cooldown: 6.0,
            story_compute: 1.0,
            story_revenue: 1.0,
            log: Vec::new(),
            ending: None,
            clicks: 0,
            low_trust_time: 0.0,
            era_shown: 0,
            cues: Vec::new(),
        }
    }
}

/// Multipliers from research, folded once per query.
#[derive(Debug, Clone, Copy)]
pub struct Mults {
    pub compute: f64,
    pub train: f64,
    pub data: f64,
    pub revenue: f64,
    pub inference: f64,
    pub research: f64,
    pub safety: f64,
    pub click: f64,
    pub power: f64,
    pub risk: f64,
}

/// This instant's flows, derived from the state (never saved).
#[derive(Debug, Clone, Copy, Default)]
pub struct Rates {
    /// Compute after power limits, FLOP/s.
    pub compute: f64,
    pub train_compute: f64,
    pub inference: f64,
    pub inference_need: f64,
    /// Share of product demand served (0–1).
    pub service: f64,
    pub power_need: f64,
    pub power_supply: f64,
    /// Share of the power need that is met (0–1).
    pub power_ratio: f64,
    /// Share of used power that pollutes (0–1).
    pub dirty: f64,
    pub data: f64,
    pub research: f64,
    pub safety: f64,
    /// Dollars per second, after policies.
    pub revenue: f64,
    pub trust: f64,
    pub planet: f64,
    pub risk: f64,
    pub alignment: f64,
}

impl Game {
    // ── Queries ─────────────────────────────────────────────────

    pub fn has_flag(&self, flag: &str) -> bool {
        self.flags.iter().any(|f| f == flag)
    }

    pub fn set_flag(&mut self, flag: &str) {
        if !self.has_flag(flag) {
            self.flags.push(flag.to_string());
        }
    }

    pub fn era(&self) -> usize {
        content::era_of(self.generation)
    }

    pub fn policy(&self, i: usize) -> bool {
        self.policies.get(i).copied().unwrap_or(false)
    }

    pub fn counts(&self, shop: Shop) -> &[u32] {
        match shop {
            Shop::Hardware => &self.hardware,
            Shop::Data => &self.sources,
            Shop::Power => &self.power,
            Shop::Staff => &self.staff,
        }
    }

    fn counts_mut(&mut self, shop: Shop) -> &mut Vec<u32> {
        match shop {
            Shop::Hardware => &mut self.hardware,
            Shop::Data => &mut self.sources,
            Shop::Power => &mut self.power,
            Shop::Staff => &mut self.staff,
        }
    }

    pub fn count(&self, shop: Shop, i: usize) -> u32 {
        self.counts(shop).get(i).copied().unwrap_or(0)
    }

    pub fn mults(&self) -> Mults {
        let mut m = Mults {
            compute: self.story_compute,
            train: 1.0,
            data: 1.0,
            revenue: self.story_revenue,
            inference: 1.0,
            research: 1.0,
            safety: 1.0,
            click: 1.0,
            power: 1.0,
            risk: 1.0,
        };
        for (i, node) in content::RESEARCH.iter().enumerate() {
            if !self.research.get(i).copied().unwrap_or(false) {
                continue;
            }
            for boost in node.boosts {
                match *boost {
                    Boost::Compute(x) => m.compute *= x,
                    Boost::TrainEfficiency(x) => m.train *= x,
                    Boost::Data(x) => m.data *= x,
                    Boost::Revenue(x) => m.revenue *= x,
                    Boost::Inference(x) => m.inference *= x,
                    Boost::Research(x) => m.research *= x,
                    Boost::Safety(x) => m.safety *= x,
                    Boost::Click(x) => m.click *= x,
                    Boost::Power(x) => m.power *= x,
                    Boost::Risk(x) => m.risk *= x,
                    Boost::Trust(_) | Boost::Flag(_) => {}
                }
            }
        }
        if self.policy(content::POLICY_OPEN) {
            m.research *= 1.5;
            m.revenue *= 0.75;
        }
        m
    }

    /// Risk carried by the deployed model.
    pub fn risk(&self) -> f64 {
        content::base_risk(self.generation) * self.mults().risk
    }

    /// 0–100: how far the deployed model's goals can be trusted.
    pub fn alignment(&self) -> f64 {
        let risk = self.risk();
        if risk <= 0.0 {
            return (100.0 + self.align_bonus).clamp(0.0, 100.0);
        }
        (100.0 * self.safety / (self.safety + risk) + self.align_bonus).clamp(0.0, 100.0)
    }

    pub fn rates(&self) -> Rates {
        let m = self.mults();
        let mut r = Rates::default();

        // Power.
        let raw_compute: f64 = content::HARDWARE
            .iter()
            .zip(&self.hardware)
            .map(|(h, &n)| h.output * n as f64)
            .sum();
        r.power_need = content::HARDWARE
            .iter()
            .zip(&self.hardware)
            .map(|(h, &n)| h.energy * n as f64)
            .sum::<f64>()
            * m.power;
        let mut dirty_kw = content::BASE_POWER_KW * 0.6;
        r.power_supply = content::BASE_POWER_KW;
        for (p, &n) in content::POWER.iter().zip(&self.power) {
            r.power_supply += p.output * n as f64;
            dirty_kw += p.output * n as f64 * p.energy;
        }
        r.power_ratio = if r.power_need <= r.power_supply {
            1.0
        } else {
            r.power_supply / r.power_need
        };
        r.dirty = if r.power_supply > 0.0 {
            dirty_kw / r.power_supply
        } else {
            0.0
        };

        r.compute = raw_compute * m.compute * r.power_ratio;
        if self.training.is_some() {
            r.train_compute = r.compute * self.train_share;
            r.inference = r.compute - r.train_compute;
        } else {
            r.inference = r.compute;
        }

        // Products.
        let mut demand = 0.0;
        let mut trust_drift = 0.0;
        for (p, &level) in content::PRODUCTS.iter().zip(&self.products) {
            if level == 0 {
                continue;
            }
            let newer = self.generation.saturating_sub(p.unlock_gen) as i32;
            let quality = 1.5f64.powi(newer);
            demand += p.revenue * level as f64 * quality;
            r.inference_need += p.compute * level as f64 / m.inference;
            trust_drift += p.trust * level.min(5) as f64;
        }
        r.service = if r.inference_need <= 0.0 {
            1.0
        } else {
            (r.inference / r.inference_need).min(1.0)
        };
        let trust_mult = 0.4 + self.trust / 100.0 * 1.2;
        let mut revenue = demand * r.service * m.revenue * trust_mult;
        if self.policy(content::POLICY_LOBBY) {
            revenue *= 0.98;
            trust_drift -= 0.012;
        }
        if self.policy(content::POLICY_OFFSETS) {
            revenue *= 0.9;
        }
        r.revenue = revenue;

        // Data, research, safety.
        let sources: f64 = content::DATA_SOURCES
            .iter()
            .zip(&self.sources)
            .map(|(s, &n)| s.output * n as f64)
            .sum();
        r.data = sources * m.data;
        if self.policy(content::POLICY_USER_DATA) {
            r.data *= 1.8;
            trust_drift -= 0.025;
        }
        for (i, (s, &n)) in content::STAFF.iter().zip(&self.staff).enumerate() {
            if i < content::FIRST_SAFETY_STAFF {
                r.research += s.output * n as f64 * m.research;
            } else {
                r.safety += s.output * n as f64 * m.safety;
            }
        }
        if self.policy(content::POLICY_OPEN) {
            trust_drift += 0.01;
        }

        // Trust drifts back towards the middle, slowly.
        trust_drift += (55.0 - self.trust) * 0.004;
        r.trust = trust_drift;

        // Planet.
        let damage = match self.era() {
            0 => 0.0,
            1 => 0.005,
            2 => 0.025,
            3 => 0.045,
            _ => 0.07,
        };
        let mut planet = if self.policy(content::POLICY_OFFSETS) {
            0.0
        } else {
            -damage * r.dirty * r.power_ratio.max(0.25)
        };
        let steward = self.products[content::STEWARDSHIP] as f64;
        if steward > 0.0 {
            let a = self.alignment();
            planet += 0.004 * steward * (a - 50.0) / 50.0 * r.service;
        }
        r.planet = planet;

        r.risk = self.risk();
        r.alignment = self.alignment();
        r
    }

    // ── Prices ─────────────────────────────────────────────────

    pub fn cost(&self, shop: Shop, i: usize) -> f64 {
        let item = &shop.table()[i];
        item.base_cost * item.growth.powi(self.count(shop, i) as i32)
    }

    pub fn is_unlocked(&self, shop: Shop, i: usize) -> bool {
        let item = &shop.table()[i];
        if self.generation < item.unlock_gen {
            return false;
        }
        !(shop == Shop::Power && i == 4 && !self.has_flag("fusion"))
    }

    pub fn can_buy(&self, shop: Shop, i: usize) -> bool {
        self.ending.is_none() && self.is_unlocked(shop, i) && self.money >= self.cost(shop, i)
    }

    pub fn buy(&mut self, shop: Shop, i: usize) -> bool {
        if !self.can_buy(shop, i) {
            return false;
        }
        self.money -= self.cost(shop, i);
        self.counts_mut(shop)[i] += 1;
        self.cues.push(Cue::Bought);
        true
    }

    /// Cost of the next level of product `i` (its launch at level 0).
    pub fn product_cost(&self, i: usize) -> f64 {
        let p = &content::PRODUCTS[i];
        p.launch * content::PRODUCT_LEVEL_GROWTH.powi(self.products[i] as i32)
    }

    pub fn product_unlocked(&self, i: usize) -> bool {
        let p = &content::PRODUCTS[i];
        self.generation >= p.unlock_gen && (p.needs_flag.is_empty() || self.has_flag(p.needs_flag))
    }

    pub fn can_upgrade_product(&self, i: usize) -> bool {
        self.ending.is_none() && self.product_unlocked(i) && self.money >= self.product_cost(i)
    }

    pub fn upgrade_product(&mut self, i: usize) -> bool {
        if !self.can_upgrade_product(i) {
            return false;
        }
        self.money -= self.product_cost(i);
        self.products[i] += 1;
        if self.products[i] == 1 {
            let name = content::PRODUCTS[i].name;
            self.log(format!("Launched {name}."), LogKind::Good);
        }
        self.cues.push(Cue::Bought);
        true
    }

    pub fn research_unlocked(&self, i: usize) -> bool {
        self.generation >= content::RESEARCH[i].unlock_gen
    }

    pub fn can_research(&self, i: usize) -> bool {
        self.ending.is_none()
            && !self.research[i]
            && self.research_unlocked(i)
            && self.rp >= content::RESEARCH[i].cost
    }

    pub fn do_research(&mut self, i: usize) -> bool {
        if !self.can_research(i) {
            return false;
        }
        let node = &content::RESEARCH[i];
        self.rp -= node.cost;
        self.research[i] = true;
        for boost in node.boosts {
            match *boost {
                Boost::Trust(t) => self.add_trust(t),
                Boost::Flag(f) => self.set_flag(f),
                _ => {}
            }
        }
        self.log(format!("Research: {}.", node.name), LogKind::Good);
        self.cues.push(Cue::Bought);
        true
    }

    pub fn policy_unlocked(&self, i: usize) -> bool {
        self.generation >= content::POLICIES[i].unlock_gen
    }

    pub fn toggle_policy(&mut self, i: usize) -> bool {
        if !self.policy_unlocked(i) || self.ending.is_some() {
            return false;
        }
        self.policies[i] = !self.policies[i];
        let state = if self.policies[i] { "on" } else { "off" };
        self.log(
            format!("Policy {state}: {}.", content::POLICIES[i].name),
            LogKind::Info,
        );
        true
    }

    // ── Training ───────────────────────────────────────────────

    /// The next model to train, if any is left.
    pub fn next_model(&self) -> Option<usize> {
        (self.generation < content::MODELS.len()).then_some(self.generation)
    }

    /// FLOP the next run needs, with research and policies applied.
    pub fn run_flop(&self, model: usize) -> f64 {
        let evals = if self.policy(content::POLICY_EVALS) {
            1.3
        } else {
            1.0
        };
        content::MODELS[model].flop * evals / self.mults().train
    }

    pub fn can_start_training(&self) -> bool {
        if self.training.is_some() || self.ending.is_some() {
            return false;
        }
        let Some(model) = self.next_model() else {
            return false;
        };
        let m = &content::MODELS[model];
        self.data >= m.data && self.money >= m.cost
    }

    pub fn start_training(&mut self) -> bool {
        if !self.can_start_training() {
            return false;
        }
        let Some(model) = self.next_model() else {
            return false;
        };
        let m = &content::MODELS[model];
        self.data -= m.data;
        self.money -= m.cost;
        self.training = Some(Training {
            model,
            progress: 0.0,
            needed: self.run_flop(model),
        });
        self.log(format!("Training run started: {}.", m.name), LogKind::Info);
        true
    }

    /// FLOP one manual gradient step adds.
    pub fn click_power(&self) -> f64 {
        let r = self.rates();
        self.mults().click * (2e12 + r.compute * 0.25)
    }

    /// A manual gradient step. Returns the FLOP added (0 if no run).
    pub fn gradient_step(&mut self) -> f64 {
        if self.training.is_none() || self.ending.is_some() || self.pending.is_some() {
            return 0.0;
        }
        let power = self.click_power();
        self.clicks += 1;
        if let Some(t) = &mut self.training {
            t.progress += power;
        }
        self.finish_training_if_done();
        power
    }

    fn finish_training_if_done(&mut self) {
        let done = matches!(&self.training, Some(t) if t.progress >= t.needed);
        if !done {
            return;
        }
        let Some(t) = self.training.take() else {
            return;
        };
        let before = self.era();
        self.generation = t.model + 1;
        let m = &content::MODELS[t.model];
        if self.policy(content::POLICY_EVALS) {
            self.safety += 0.4 * self.risk();
        }
        self.log(format!("{} deployed. {}", m.name, m.tagline), LogKind::Good);
        self.cues.push(Cue::ModelDeployed(self.generation));
        if self.era() != before {
            self.cues.push(Cue::EraBegins(self.era()));
        }
    }

    // ── Story ──────────────────────────────────────────────────

    pub fn add_trust(&mut self, t: f64) {
        self.trust = (self.trust + t).clamp(0.0, 100.0);
    }

    /// Income-scaled amount: `seconds` of current revenue, at least `floor`.
    pub fn income_scaled(&self, seconds: f64, floor: f64) -> f64 {
        if seconds == 0.0 {
            return floor;
        }
        let v = self.rates().revenue * seconds;
        if seconds > 0.0 {
            v.max(floor)
        } else {
            v.min(floor)
        }
    }

    pub fn apply(&mut self, fx: &Effects) {
        let money = self.income_scaled(fx.money_s, fx.money);
        self.money = (self.money + money).max(0.0);
        if money > 0.0 {
            self.total_money += money;
        }
        let r = self.rates();
        self.data = (self.data + fx.data_s * r.data + fx.data).max(0.0);
        self.rp = (self.rp + fx.rp_s * r.research.max(1.0)).max(0.0);
        self.add_trust(fx.trust);
        self.planet = (self.planet + fx.planet).clamp(0.0, 100.0);
        let risk = self.risk().max(content::base_risk(1));
        self.safety = (self.safety + fx.safety * risk).max(0.0);
        self.align_bonus += fx.align;
        if fx.compute != 0.0 {
            self.story_compute *= fx.compute;
        }
        if fx.revenue != 0.0 {
            self.story_revenue *= fx.revenue;
        }
        if fx.training != 0.0
            && let Some(t) = &mut self.training
        {
            t.progress = (t.progress + t.needed * fx.training).clamp(0.0, t.needed);
        }
        for f in &fx.flags {
            self.set_flag(f);
        }
    }

    /// Picks the waiting event's choice `index`. Returns `false` if there
    /// is no such event or choice, or the choice is locked.
    pub fn choose(&mut self, index: usize) -> bool {
        let Some(id) = self.pending.clone() else {
            return false;
        };
        let Some(event) = story::story().event(&id) else {
            self.pending = None;
            return false;
        };
        let Some(choice) = event.choices.get(index) else {
            return false;
        };
        if !story::choice_open(self, choice) {
            return false;
        }
        self.apply(&choice.effects);
        if !choice.result.is_empty() {
            self.log(choice.result.clone(), LogKind::Story);
        }
        self.pending = None;
        self.event_cooldown = EVENT_GAP;
        if let Some(end) = &choice.end {
            let ending = super::endings::resolve(self, end);
            self.ending = Some(ending.to_string());
        }
        true
    }

    pub fn log(&mut self, text: impl Into<String>, kind: LogKind) {
        self.log.push(LogEntry {
            time: self.time,
            text: text.into(),
            kind,
        });
        if self.log.len() > 80 {
            self.log.remove(0);
        }
    }

    // ── Tick ───────────────────────────────────────────────────

    /// Advances the run by `dt` seconds. The world holds still while a
    /// story event waits for a choice, and after an ending.
    pub fn tick(&mut self, dt: f64) {
        if self.ending.is_some() || self.pending.is_some() || dt <= 0.0 {
            return;
        }
        // Big steps (tests, catch-up) are cut so thresholds stay sharp.
        let mut left = dt;
        while left > 0.0 && self.pending.is_none() && self.ending.is_none() {
            let step = left.min(0.25);
            self.step(step);
            left -= step;
        }
    }

    fn step(&mut self, dt: f64) {
        let r = self.rates();
        self.time += dt;
        self.money += r.revenue * dt;
        self.total_money += r.revenue * dt;
        self.data += r.data * dt;
        self.rp += r.research * dt;
        self.safety += r.safety * dt;
        self.trust = (self.trust + r.trust * dt).clamp(0.0, 100.0);
        self.planet = (self.planet + r.planet * dt).clamp(0.0, 100.0);
        if let Some(t) = &mut self.training {
            t.progress += r.train_compute * dt;
        }
        self.finish_training_if_done();

        if self.trust < 8.0 && self.generation >= 6 {
            self.low_trust_time += dt;
        } else {
            self.low_trust_time = (self.low_trust_time - dt).max(0.0);
        }

        self.event_cooldown -= dt;
        if self.pending.is_none()
            && let Some(id) = story::next_event(self)
        {
            self.seen.push(id.clone());
            self.pending = Some(id);
            self.cues.push(Cue::EventOpened);
        }
    }

    /// Fixes a loaded save whose tables are shorter or longer than now.
    pub fn normalize(&mut self) {
        self.hardware.resize(content::HARDWARE.len(), 0);
        self.sources.resize(content::DATA_SOURCES.len(), 0);
        self.power.resize(content::POWER.len(), 0);
        self.staff.resize(content::STAFF.len(), 0);
        self.products.resize(content::PRODUCTS.len(), 0);
        self.research.resize(content::RESEARCH.len(), false);
        self.policies.resize(content::POLICIES.len(), false);
        self.train_share = self.train_share.clamp(0.0, 1.0);
        self.generation = self.generation.min(content::MODELS.len());
        if let Some(id) = &self.pending
            && story::story().event(id).is_none()
        {
            self.pending = None;
        }
    }
}
