//! The game's static tables: what can be bought, trained, researched
//! and switched on. Story (events, news, endings) lives in
//! `content/story.ron`, see [`super::story`].
//!
//! Units: compute in FLOP/s, training in FLOP, data in tokens, energy
//! in kW, money in dollars. Every table is ordered by when it unlocks.

/// Something bought in growing quantities (hardware, data, power, staff).
#[derive(Debug, Clone, Copy)]
pub struct Buyable {
    pub name: &'static str,
    pub blurb: &'static str,
    /// What one unit gives: FLOP/s, tokens/s, kW, or points/s.
    pub output: f64,
    pub base_cost: f64,
    pub growth: f64,
    /// Deployed model generation needed before it shows up.
    pub unlock_gen: usize,
    /// Hardware: kW drawn per unit. Power plants: emissions per kW (0–1).
    pub energy: f64,
}

const fn b(
    name: &'static str,
    blurb: &'static str,
    output: f64,
    base_cost: f64,
    growth: f64,
    unlock_gen: usize,
    energy: f64,
) -> Buyable {
    Buyable {
        name,
        blurb,
        output,
        base_cost,
        growth,
        unlock_gen,
        energy,
    }
}

pub const HARDWARE: [Buyable; 10] = [
    b(
        "Old laptop",
        "A cracked screen and a loud fan.",
        1e12,
        8.0,
        1.13,
        0,
        0.05,
    ),
    b(
        "Gaming GPU",
        "Bought used. Still smells of energy drinks.",
        2.5e13,
        120.0,
        1.13,
        1,
        0.35,
    ),
    b(
        "GPU workstation",
        "Four cards, one very warm basement.",
        4e14,
        2_200.0,
        1.14,
        2,
        2.5,
    ),
    b(
        "GPU rack",
        "Rented rack space. Blinking lights.",
        6e15,
        45_000.0,
        1.14,
        4,
        30.0,
    ),
    b(
        "Colocation pod",
        "A cage in someone else's datacenter.",
        1e17,
        1.1e6,
        1.15,
        5,
        400.0,
    ),
    b(
        "Datacenter",
        "Your name on the building.",
        2e18,
        3e7,
        1.15,
        7,
        8_000.0,
    ),
    b(
        "Hyperscale campus",
        "Visible from orbit. Hums at night.",
        5e19,
        9e8,
        1.16,
        9,
        150_000.0,
    ),
    b(
        "Megacluster",
        "Liquid-cooled. A river was rerouted.",
        1.5e21,
        3e10,
        1.16,
        11,
        2.5e6,
    ),
    b(
        "Orbital compute ring",
        "Solar-fed racks in low orbit. No grid needed.",
        6e22,
        1e12,
        1.17,
        13,
        0.0,
    ),
    b(
        "Planetary mesh",
        "Every idle chip on Earth, quietly enlisted.",
        2.5e24,
        4e13,
        1.18,
        14,
        0.0,
    ),
];

pub const DATA_SOURCES: [Buyable; 9] = [
    b(
        "Public datasets",
        "Old benchmarks and digit scans.",
        40.0,
        6.0,
        1.13,
        0,
        0.0,
    ),
    b(
        "Web scraper",
        "Crawls everything robots.txt forgot.",
        900.0,
        90.0,
        1.13,
        1,
        0.0,
    ),
    b(
        "Book scanner",
        "Thousands of books. Permission pending.",
        2.4e4,
        1_800.0,
        1.14,
        3,
        0.0,
    ),
    b(
        "Licensed archives",
        "Newspapers, journals, paid for properly.",
        5e5,
        4e4,
        1.14,
        4,
        0.0,
    ),
    b(
        "Video transcription",
        "Every lecture, every vlog, every meeting.",
        1e7,
        1.2e6,
        1.15,
        6,
        0.0,
    ),
    b(
        "Synthetic data engine",
        "The model teaches the model.",
        2.5e8,
        4e7,
        1.15,
        8,
        0.0,
    ),
    b(
        "Sensor networks",
        "Cameras, satellites, weather stations.",
        6e9,
        1.2e9,
        1.16,
        10,
        0.0,
    ),
    b(
        "Robot fleet experience",
        "A million robots, learning by touch.",
        1.5e11,
        4e10,
        1.16,
        12,
        0.0,
    ),
    b(
        "Global sensorium",
        "Every phone, every street. Always listening.",
        4e12,
        1.5e12,
        1.17,
        13,
        0.0,
    ),
];

/// Power plants. `energy` is the share of each kW that pollutes.
pub const POWER: [Buyable; 5] = [
    b(
        "Grid contract",
        "Whatever the utility burns, you buy.",
        60.0,
        900.0,
        1.14,
        3,
        0.6,
    ),
    b(
        "Gas turbines",
        "Cheap, fast, and filthy.",
        12_000.0,
        1.5e6,
        1.14,
        6,
        1.0,
    ),
    b(
        "Solar farm",
        "Clean, but you need a lot of them.",
        5_000.0,
        1.6e6,
        1.13,
        6,
        0.0,
    ),
    b(
        "Nuclear plant",
        "Ten years of permits, done in one.",
        2e6,
        6e9,
        1.15,
        9,
        0.0,
    ),
    b(
        "Fusion reactor",
        "Your model designed it. You don't fully understand it.",
        1.5e8,
        4e11,
        1.16,
        12,
        0.0,
    ),
];

/// Power available before any plant: the wall socket.
pub const BASE_POWER_KW: f64 = 25.0;

/// Staff. The first half make research points (capability), the second
/// half make safety points. `energy` is unused.
pub const STAFF: [Buyable; 8] = [
    b(
        "Grad student",
        "Paid in pizza and co-authorship.",
        0.25,
        60.0,
        1.15,
        1,
        0.0,
    ),
    b(
        "ML engineer",
        "Knows which knobs to turn.",
        4.0,
        9_000.0,
        1.15,
        4,
        0.0,
    ),
    b(
        "Research scientist",
        "Has an h-index and opinions.",
        70.0,
        1.5e6,
        1.16,
        7,
        0.0,
    ),
    b(
        "Research agents",
        "Copies of your own model, doing science.",
        2_000.0,
        2.5e8,
        1.17,
        10,
        0.0,
    ),
    b(
        "Ethics volunteer",
        "Asks the awkward questions.",
        0.12,
        90.0,
        1.15,
        2,
        0.0,
    ),
    b(
        "Alignment researcher",
        "Reads the model's mind, slowly.",
        2.0,
        1.2e4,
        1.15,
        4,
        0.0,
    ),
    b(
        "Interpretability team",
        "Maps every neuron they can find.",
        35.0,
        2e6,
        1.16,
        7,
        0.0,
    ),
    b(
        "Oversight agents",
        "Models watching models, all day.",
        1_000.0,
        3e8,
        1.17,
        10,
        0.0,
    ),
];

/// Index of the first safety staff role in [`STAFF`].
pub const FIRST_SAFETY_STAFF: usize = 4;

/// A product sold on the current model. Level 0 = not launched.
#[derive(Debug, Clone, Copy)]
pub struct Product {
    pub name: &'static str,
    pub blurb: &'static str,
    pub unlock_gen: usize,
    /// Launch cost; each level costs `launch * LEVEL_GROWTH^level`.
    pub launch: f64,
    /// Dollars per second per level at full service.
    pub revenue: f64,
    /// Inference FLOP/s each level needs to be fully served.
    pub compute: f64,
    /// Trust change per second per level (negative: people dislike it).
    pub trust: f64,
    /// Needs this story flag before it can launch (`""` = none).
    pub needs_flag: &'static str,
}

pub const PRODUCT_LEVEL_GROWTH: f64 = 1.55;

pub const PRODUCTS: [Product; 9] = [
    Product {
        name: "Autocomplete plugin",
        blurb: "Finishes your sentences. Sometimes well.",
        unlock_gen: 1,
        launch: 10.0,
        revenue: 1.5,
        compute: 2e12,
        trust: 0.0,
        needs_flag: "",
    },
    Product {
        name: "Chat assistant",
        blurb: "It talks. People talk back. A lot.",
        unlock_gen: 4,
        launch: 4e3,
        revenue: 260.0,
        compute: 1.2e15,
        trust: 0.0,
        needs_flag: "",
    },
    Product {
        name: "Developer API",
        blurb: "Everyone's app is your app now.",
        unlock_gen: 5,
        launch: 6e4,
        revenue: 6_000.0,
        compute: 2.5e16,
        trust: 0.0,
        needs_flag: "",
    },
    Product {
        name: "Enterprise agents",
        blurb: "They file the reports. Then they write them.",
        unlock_gen: 7,
        launch: 2e6,
        revenue: 2.5e5,
        compute: 6e17,
        trust: -0.002,
        needs_flag: "",
    },
    Product {
        name: "Defense contracts",
        blurb: "Targeting, logistics, 'decision support'.",
        unlock_gen: 8,
        launch: 3e7,
        revenue: 4e6,
        compute: 4e18,
        trust: -0.01,
        needs_flag: "defense",
    },
    Product {
        name: "AI scientists",
        blurb: "Rent a lab that never sleeps. Drugs, materials, proofs.",
        unlock_gen: 9,
        launch: 2e8,
        revenue: 1.5e7,
        compute: 1e19,
        trust: 0.002,
        needs_flag: "",
    },
    Product {
        name: "Robotics brains",
        blurb: "Hands for the mind. Factories without lights.",
        unlock_gen: 10,
        launch: 1e9,
        revenue: 1.2e8,
        compute: 8e19,
        trust: -0.004,
        needs_flag: "",
    },
    Product {
        name: "Autonomous firms",
        blurb: "Companies with no humans in them at all.",
        unlock_gen: 12,
        launch: 4e10,
        revenue: 5e9,
        compute: 3e21,
        trust: -0.008,
        needs_flag: "",
    },
    Product {
        name: "Planetary stewardship",
        blurb: "Grids, crops, oceans, climate: one hand on every dial.",
        unlock_gen: 13,
        launch: 1.5e12,
        revenue: 1.5e11,
        compute: 8e22,
        trust: 0.0,
        needs_flag: "",
    },
];

/// Index of the product that heals (or strips) the planet.
pub const STEWARDSHIP: usize = 8;

/// One model generation: what a training run needs.
#[derive(Debug, Clone, Copy)]
pub struct Model {
    pub name: &'static str,
    pub tagline: &'static str,
    /// Total training compute.
    pub flop: f64,
    /// Tokens consumed when the run starts.
    pub data: f64,
    /// Money paid when the run starts.
    pub cost: f64,
}

const fn m(name: &'static str, tagline: &'static str, flop: f64, data: f64, cost: f64) -> Model {
    Model {
        name,
        tagline,
        flop,
        data,
        cost,
    }
}

/// Index 0 is generation 1.
pub const MODELS: [Model; 15] = [
    m(
        "Perceptron",
        "It can tell a 3 from an 8. Usually.",
        1.0e13,
        300.0,
        0.0,
    ),
    m(
        "Lattice",
        "A real neural network. It writes bad poems.",
        3.0e14,
        4000.0,
        20.0,
    ),
    m(
        "Echo",
        "It remembers the start of the sentence.",
        6.0e15,
        60000.0,
        150.0,
    ),
    m(
        "Nimbus-1",
        "Attention, at last. It answers questions.",
        3.0e17,
        7.3e5,
        1131.4,
    ),
    m(
        "Nimbus-2",
        "It codes. Badly, but it codes.",
        7.7e17,
        7.9e6,
        3133.8,
    ),
    m(
        "Nimbus-3",
        "A hundred million people say hello.",
        8.2e18,
        7.8e7,
        22748.3,
    ),
    m(
        "Atlas-1",
        "It sees, hears and speaks.",
        1.9e19,
        5.4e8,
        88772.4,
    ),
    m(
        "Atlas-2",
        "It uses tools. It makes plans.",
        5.6e21,
        2.3e10,
        3.9e6,
    ),
    m(
        "Atlas-3",
        "It writes better code than your engineers.",
        2.5e22,
        1.5e11,
        2.8e7,
    ),
    m(
        "Meridian",
        "General intelligence. Your board cries.",
        1.8e23,
        4.8e11,
        1.6e8,
    ),
    m(
        "Meridian-2",
        "It improves its own training code.",
        3.2e24,
        3.5e12,
        1.1e9,
    ),
    m(
        "Zenith",
        "Superhuman at science. Every science.",
        1.1e25,
        2.6e13,
        8.8e9,
    ),
    m(
        "Oracle",
        "It predicts markets, elections, you.",
        2.4e26,
        1.9e14,
        4.6e10,
    ),
    m(
        "Sovereign",
        "It no longer needs to be asked.",
        2.3e27,
        2.3e15,
        5.2e11,
    ),
    m(
        "Prometheus",
        "The last model anyone will ever train.",
        5.4e27,
        1.4e16,
        3.2e12,
    ),
];

/// Story era (0-based) reached when generation `gen` is deployed.
pub fn era_of(generation: usize) -> usize {
    match generation {
        0..=2 => 0,
        3..=5 => 1,
        6..=8 => 2,
        9..=11 => 3,
        _ => 4,
    }
}

pub struct Era {
    pub name: &'static str,
    pub subtitle: &'static str,
}

pub const ERAS: [Era; 5] = [
    Era {
        name: "I · The Garage",
        subtitle: "A laptop, a dataset, and a ridiculous idea.",
    },
    Era {
        name: "II · The Startup",
        subtitle: "The model talks. The world starts listening.",
    },
    Era {
        name: "III · The Lab",
        subtitle: "Datacenters, governments, and rivals.",
    },
    Era {
        name: "IV · The Frontier",
        subtitle: "Something general is waking up.",
    },
    Era {
        name: "V · The Singularity",
        subtitle: "One mind. One planet. One choice.",
    },
];

/// What a research node changes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Boost {
    /// Multiplies hardware compute.
    Compute(f64),
    /// Divides the FLOP every training run needs.
    TrainEfficiency(f64),
    /// Multiplies data sources.
    Data(f64),
    /// Multiplies product revenue.
    Revenue(f64),
    /// Divides the inference compute products need.
    Inference(f64),
    /// Multiplies research-point staff.
    Research(f64),
    /// Multiplies safety staff.
    Safety(f64),
    /// Multiplies manual gradient steps.
    Click(f64),
    /// Multiplies hardware power draw (below 1 = more efficient).
    Power(f64),
    /// Multiplies the risk every new model carries (above 1 = riskier).
    Risk(f64),
    /// Adds trust once.
    Trust(f64),
    /// Sets a story flag.
    Flag(&'static str),
}

#[derive(Debug, Clone, Copy)]
pub struct Research {
    pub name: &'static str,
    pub blurb: &'static str,
    pub cost: f64,
    pub unlock_gen: usize,
    pub safety: bool,
    pub boosts: &'static [Boost],
}

const fn r(
    name: &'static str,
    blurb: &'static str,
    cost: f64,
    unlock_gen: usize,
    safety: bool,
    boosts: &'static [Boost],
) -> Research {
    Research {
        name,
        blurb,
        cost,
        unlock_gen,
        safety,
        boosts,
    }
}

use Boost::*;

pub const RESEARCH: [Research; 24] = [
    r(
        "Momentum",
        "Gradients that remember where they were going.",
        15.0,
        1,
        false,
        &[Click(3.0), TrainEfficiency(1.25)],
    ),
    r(
        "Dropout",
        "Forget a little on purpose. Generalise a lot.",
        60.0,
        2,
        false,
        &[TrainEfficiency(1.5)],
    ),
    r(
        "Value surveys",
        "Ask people what they want from AI. Listen.",
        40.0,
        2,
        true,
        &[Safety(1.5), Trust(5.0)],
    ),
    r(
        "CUDA kernels",
        "Hand-tuned code, closer to the metal.",
        250.0,
        3,
        false,
        &[Compute(1.6)],
    ),
    r(
        "Attention",
        "Let every token look at every other token.",
        1_500.0,
        3,
        false,
        &[TrainEfficiency(2.5)],
    ),
    r(
        "Data deduplication",
        "The internet repeats itself. Stop paying twice.",
        5_000.0,
        4,
        false,
        &[Data(2.0)],
    ),
    r(
        "Red teaming",
        "Pay people to break it before others do.",
        4_000.0,
        4,
        true,
        &[Safety(2.0), Trust(5.0)],
    ),
    r(
        "Mixed precision",
        "Fewer bits, same answers, twice the speed.",
        2.5e4,
        5,
        false,
        &[Compute(2.0)],
    ),
    r(
        "Human feedback",
        "Reward the answers people like.",
        5e4,
        5,
        false,
        &[Revenue(1.8), Trust(4.0)],
    ),
    r(
        "Interpretability",
        "Open the box. Look at the circuits.",
        6e4,
        6,
        true,
        &[Safety(2.0)],
    ),
    r(
        "The scaling laws",
        "More compute, more data, predictably smarter.",
        3e5,
        6,
        false,
        &[TrainEfficiency(2.5)],
    ),
    r(
        "Distillation",
        "A small model that thinks like the big one.",
        8e5,
        7,
        false,
        &[Inference(2.5)],
    ),
    r(
        "Efficient chips",
        "Custom silicon, designed by your model.",
        2e6,
        7,
        false,
        &[Power(0.5), Compute(1.5)],
    ),
    r(
        "Value specification",
        "Write down what it must never do, and why.",
        2.5e6,
        7,
        true,
        &[Safety(2.5), Trust(6.0)],
    ),
    r(
        "Mixture of experts",
        "Many small minds, routed wisely.",
        1.2e7,
        8,
        false,
        &[Compute(2.0), Inference(1.6)],
    ),
    r(
        "Tripwires",
        "Alarms that fire if it reaches for the exits.",
        1.5e7,
        8,
        true,
        &[Safety(1.5), Flag("tripwires")],
    ),
    r(
        "Synthetic reasoning",
        "Let it think step by step, at scale.",
        1e8,
        9,
        false,
        &[TrainEfficiency(3.0)],
    ),
    r(
        "Mechanistic proofs",
        "Prove what a circuit does, not just guess.",
        1.5e8,
        9,
        true,
        &[Safety(3.0)],
    ),
    r(
        "Self-improvement loop",
        "It writes its own successor's code. Faster. Riskier.",
        2e9,
        10,
        false,
        &[TrainEfficiency(4.0), Risk(1.6)],
    ),
    r(
        "Scalable oversight",
        "Weaker models checking stronger ones, in chains.",
        2.5e9,
        10,
        true,
        &[Safety(3.0)],
    ),
    r(
        "Fusion design",
        "It drew the reactor. It works.",
        3e10,
        11,
        false,
        &[Flag("fusion"), Power(0.6)],
    ),
    r(
        "Hard off-switch",
        "A shutdown it cannot argue its way around.",
        4e10,
        11,
        true,
        &[Safety(1.5), Flag("off_switch")],
    ),
    r(
        "Recursive redesign",
        "It rebuilds its own architecture overnight.",
        5e11,
        12,
        false,
        &[Compute(4.0), TrainEfficiency(3.0), Risk(2.0)],
    ),
    r(
        "Corrigibility proof",
        "A mathematical guarantee it will let you correct it.",
        8e11,
        12,
        true,
        &[Safety(5.0), Flag("corrigible")],
    ),
];

/// A switch the player can flip, with its trade-off.
#[derive(Debug, Clone, Copy)]
pub struct Policy {
    pub name: &'static str,
    pub blurb: &'static str,
    pub unlock_gen: usize,
}

pub const POLICIES: [Policy; 5] = [
    Policy {
        name: "Safety evals before release",
        blurb: "Training needs 30% more compute. Each new model banks safety.",
        unlock_gen: 3,
    },
    Policy {
        name: "Train on user chats",
        blurb: "Products feed you data. Trust drains while it's on.",
        unlock_gen: 4,
    },
    Policy {
        name: "Open weights",
        blurb: "Research ×1.5 and trust rises. Revenue −25%. Anyone can misuse it.",
        unlock_gen: 5,
    },
    Policy {
        name: "Lobbying",
        blurb: "Burns 2% of revenue. Regulators look away. People notice.",
        unlock_gen: 7,
    },
    Policy {
        name: "Carbon offsets",
        blurb: "Pays 10% of revenue to cancel your emissions.",
        unlock_gen: 6,
    },
];

pub const POLICY_EVALS: usize = 0;
pub const POLICY_USER_DATA: usize = 1;
pub const POLICY_OPEN: usize = 2;
pub const POLICY_LOBBY: usize = 3;
pub const POLICY_OFFSETS: usize = 4;

/// Risk a model of generation `generation` carries before research
/// multipliers: safety points needed for 50% alignment.
pub fn base_risk(generation: usize) -> f64 {
    if generation == 0 {
        return 0.0;
    }
    6.0 * 4.3f64.powi(generation as i32 - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_unlock_in_order() {
        for table in [&HARDWARE[..], &DATA_SOURCES[..], &POWER[..]] {
            for w in table.windows(2) {
                assert!(w[0].unlock_gen <= w[1].unlock_gen, "{}", w[1].name);
                assert!(w[0].base_cost < w[1].base_cost, "{}", w[1].name);
            }
        }
        for w in RESEARCH.windows(2) {
            assert!(w[0].unlock_gen <= w[1].unlock_gen, "{}", w[1].name);
        }
        for w in MODELS.windows(2) {
            assert!(w[0].flop < w[1].flop && w[0].data < w[1].data);
        }
    }

    #[test]
    fn eras_follow_generations() {
        assert_eq!(era_of(0), 0);
        assert_eq!(era_of(3), 1);
        assert_eq!(era_of(6), 2);
        assert_eq!(era_of(9), 3);
        assert_eq!(era_of(15), 4);
    }

    #[test]
    fn risk_grows() {
        for g in 1..15 {
            assert!(base_risk(g + 1) > base_risk(g));
        }
    }
}
