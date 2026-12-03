//! Pacing: a bot plays whole runs headless. The demo promises about an
//! hour to the first ending; careful and reckless play end differently.

use scaling_law::format::duration;
use scaling_law::sim::bot::{Bot, Style, play_run};
use scaling_law::sim::content;

fn report(style: Style, intent: &'static str) -> (scaling_law::sim::Game, Vec<f64>) {
    let mut bot = Bot::new(style);
    bot.final_intent = intent;
    let (game, landed) = play_run(bot, 3.0 * 3600.0, 0.25);
    println!("── {style:?} / {intent} ──");
    for (i, t) in landed.iter().enumerate() {
        println!(
            "  gen {:2} {:<12} at {}",
            i + 1,
            content::MODELS[i].name,
            duration(*t)
        );
    }
    println!(
        "  end {:?} at {} · alignment {:.0} · trust {:.0} · planet {:.0} · events {}",
        game.ending,
        duration(game.time),
        game.alignment(),
        game.trust,
        game.planet,
        game.seen.len()
    );
    (game, landed)
}

#[test]
fn print_pacing() {
    report(Style::Careful, "release");
    report(Style::Reckless, "release");
}

const MIN: f64 = 60.0;

#[test]
fn a_careful_run_lasts_about_an_hour_and_can_save_the_planet() {
    let (game, landed) = report(Style::Careful, "release");
    assert_eq!(landed.len(), 15, "every generation trains");
    assert!(
        game.time > 55.0 * MIN && game.time < 110.0 * MIN,
        "{}",
        duration(game.time)
    );
    assert_eq!(game.ending.as_deref(), Some("dawn"));
    // Each era takes a while: no generation lands in under 20 s after gen 3.
    for w in landed[3..].windows(2) {
        assert!(w[1] - w[0] > 20.0);
    }
}

#[test]
fn a_reckless_run_is_shorter_and_loses_the_planet() {
    let (game, landed) = report(Style::Reckless, "release");
    assert_eq!(landed.len(), 15);
    assert!(
        game.time > 35.0 * MIN && game.time < 90.0 * MIN,
        "{}",
        duration(game.time)
    );
    assert_eq!(game.ending.as_deref(), Some("quiet"));
    assert!(game.planet < 80.0, "the planet pays for gas turbines");
}

#[test]
fn other_final_choices_reach_other_endings() {
    let (g, _) = report(Style::Careful, "shutdown");
    assert_eq!(g.ending.as_deref(), Some("unplugged"));
    let (g, _) = report(Style::Careful, "share");
    assert_eq!(g.ending.as_deref(), Some("fracture"));
    let (g, _) = report(Style::Reckless, "shutdown");
    assert_eq!(g.ending.as_deref(), Some("quiet"), "it already left");
}

#[test]
#[ignore]
fn trace() {
    use scaling_law::format::{flops, money, tokens};
    use scaling_law::sim::Game;
    let mut bot = Bot::new(Style::Careful);
    let mut g = Game::default();
    let mut next = 0.0;
    while g.time < 7200.0 && g.ending.is_none() {
        bot.play(&mut g, 0.25);
        g.cues.clear();
        if g.time >= next {
            next += 60.0;
            let r = g.rates();
            println!(
                "{} gen {} ${} (+{}/s) data {} (+{}/s) compute {} svc {:.2} pow {:.2} rp {:.0} A {:.0} T {:.0} P {:.0} hw {:?} src {:?} prod {:?} staff {:?} pw {:?} train {:?}",
                duration(g.time),
                g.generation,
                money(g.money),
                money(r.revenue),
                tokens(g.data),
                tokens(r.data),
                flops(r.compute),
                r.service,
                r.power_ratio,
                g.rp,
                g.alignment(),
                g.trust,
                g.planet,
                g.hardware,
                g.sources,
                g.products,
                g.staff,
                g.power,
                g.training
                    .as_ref()
                    .map(|t| (t.model, t.progress / t.needed))
            );
        }
    }
}
