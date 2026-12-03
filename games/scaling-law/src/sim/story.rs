//! The story, read from `content/story.ron`: events with choices, news
//! headlines, era intros and endings. Writers edit the RON; this module
//! decides when each piece shows up.

use std::sync::OnceLock;

use serde::Deserialize;

use super::state::{Game, Shop};

const STORY_RON: &str = include_str!("../../content/story.ron");

/// When an event or headline may show. Every field set must hold.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Cond {
    pub gen_min: usize,
    pub gen_max: Option<usize>,
    pub flags: Vec<String>,
    pub not_flags: Vec<String>,
    pub trust_below: Option<f64>,
    pub trust_above: Option<f64>,
    pub planet_below: Option<f64>,
    pub planet_above: Option<f64>,
    pub align_below: Option<f64>,
    pub align_above: Option<f64>,
    /// Product index launched.
    pub product: Option<usize>,
    /// `(shop, index, count)`: owns at least `count` of that item.
    pub owns: Option<(String, usize, u32)>,
    pub policy_on: Option<usize>,
    pub policy_off: Option<usize>,
    /// A training run for at least this model index is on.
    pub training_model: Option<usize>,
    pub time_min: f64,
    /// Trust has been critically low for a while.
    pub trust_crisis: bool,
}

/// What a choice does. Amounts ending in `_s` are seconds of the
/// current rate (income, data, research); `safety` is a share of the
/// deployed model's risk.
#[derive(Debug, Clone, Deserialize, Default, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Effects {
    pub money_s: f64,
    /// Flat money (the floor when `money_s` is set).
    pub money: f64,
    pub data_s: f64,
    pub data: f64,
    pub rp_s: f64,
    pub trust: f64,
    pub planet: f64,
    pub safety: f64,
    pub align: f64,
    /// Multiplies compute (0 = unchanged).
    pub compute: f64,
    /// Multiplies revenue (0 = unchanged).
    pub revenue: f64,
    /// Adds a share of the running training run (negative sets it back).
    pub training: f64,
    pub flags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub label: String,
    #[serde(default)]
    pub effects: Effects,
    /// Log line once picked.
    #[serde(default)]
    pub result: String,
    /// Locked unless this flag is set.
    #[serde(default)]
    pub needs_flag: Option<String>,
    /// Ends the run; resolved by [`super::endings::resolve`].
    #[serde(default)]
    pub end: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub speaker: String,
    pub body: String,
    /// `"calm"`, `"good"`, `"bad"` or `"dread"`: the card's colour.
    #[serde(default)]
    pub tone: String,
    #[serde(default)]
    pub when: Cond,
    /// Ignores the gap between events.
    #[serde(default)]
    pub urgent: bool,
    pub choices: Vec<Choice>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct News {
    pub text: String,
    #[serde(default)]
    pub when: Cond,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EndingText {
    pub id: String,
    pub title: String,
    /// One line under the title: the planet's fate.
    pub verdict: String,
    /// `"saved"`, `"lost"` or `"uncertain"`.
    pub fate: String,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Story {
    pub eras: Vec<Vec<String>>,
    pub events: Vec<Event>,
    pub news: Vec<News>,
    pub endings: Vec<EndingText>,
}

impl Story {
    pub fn parse(text: &str) -> Result<Story, ron::error::SpannedError> {
        ron::from_str(text)
    }

    pub fn event(&self, id: &str) -> Option<&Event> {
        self.events.iter().find(|e| e.id == id)
    }

    pub fn ending(&self, id: &str) -> Option<&EndingText> {
        self.endings.iter().find(|e| e.id == id)
    }
}

/// The story built into the game (parsed once).
pub fn story() -> &'static Story {
    static STORY: OnceLock<Story> = OnceLock::new();
    STORY.get_or_init(|| match Story::parse(STORY_RON) {
        Ok(s) => s,
        Err(e) => panic!("content/story.ron does not parse: {e}"),
    })
}

fn shop_named(name: &str) -> Option<Shop> {
    match name {
        "hardware" => Some(Shop::Hardware),
        "data" => Some(Shop::Data),
        "power" => Some(Shop::Power),
        "staff" => Some(Shop::Staff),
        _ => None,
    }
}

pub fn holds(game: &Game, c: &Cond) -> bool {
    if game.generation < c.gen_min {
        return false;
    }
    if c.gen_max.is_some_and(|g| game.generation > g) {
        return false;
    }
    if !c.flags.iter().all(|f| game.has_flag(f)) {
        return false;
    }
    if c.not_flags.iter().any(|f| game.has_flag(f)) {
        return false;
    }
    if c.trust_below.is_some_and(|t| game.trust >= t) {
        return false;
    }
    if c.trust_above.is_some_and(|t| game.trust <= t) {
        return false;
    }
    if c.planet_below.is_some_and(|p| game.planet >= p) {
        return false;
    }
    if c.planet_above.is_some_and(|p| game.planet <= p) {
        return false;
    }
    let needs_alignment = c.align_below.is_some() || c.align_above.is_some();
    if needs_alignment {
        let a = game.alignment();
        if c.align_below.is_some_and(|x| a >= x) || c.align_above.is_some_and(|x| a <= x) {
            return false;
        }
    }
    if c.product
        .is_some_and(|p| game.products.get(p).copied().unwrap_or(0) == 0)
    {
        return false;
    }
    if let Some((shop, i, n)) = &c.owns {
        match shop_named(shop) {
            Some(s) if game.count(s, *i) >= *n => {}
            _ => return false,
        }
    }
    if c.policy_on.is_some_and(|p| !game.policy(p)) {
        return false;
    }
    if c.policy_off.is_some_and(|p| game.policy(p)) {
        return false;
    }
    if let Some(m) = c.training_model {
        match &game.training {
            Some(t) if t.model >= m => {}
            _ => return false,
        }
    }
    if game.time < c.time_min {
        return false;
    }
    if c.trust_crisis && game.low_trust_time < 40.0 {
        return false;
    }
    true
}

/// The next event to open now, if any: the first unseen one, in file
/// order, whose condition holds (urgent ones skip the gap).
pub fn next_event(game: &Game) -> Option<String> {
    let s = story();
    let ready = game.event_cooldown <= 0.0;
    s.events
        .iter()
        .filter(|e| ready || e.urgent)
        .find(|e| !game.seen.iter().any(|id| id == &e.id) && holds(game, &e.when))
        .map(|e| e.id.clone())
}

pub fn choice_open(game: &Game, choice: &Choice) -> bool {
    choice.needs_flag.as_ref().is_none_or(|f| game.has_flag(f))
}

/// Headlines that fit the moment, for the ticker.
pub fn headlines(game: &Game) -> Vec<&'static str> {
    story()
        .news
        .iter()
        .filter(|n| holds(game, &n.when))
        .map(|n| n.text.as_str())
        .collect()
}
