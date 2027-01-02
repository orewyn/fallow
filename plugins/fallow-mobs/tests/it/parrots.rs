//! What a player sees of the parrots of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// The UUID of `alice`, who joins without an account, as the `Owner` of a tamed animal.
const ALICE: &str = "1089854291,-1535495186,-1309222130,551476948";

/// `alice` in survival on the arena.
fn arena() -> Scenario {
    watched().console(1, "gamemode survival alice")
}

/// Where the parrot was at each step at which `alice` saw it.
fn seen(view: &View) -> Vec<(u64, [f64; 3])> {
    let all = view.entities("alice").into_iter();
    let parrots = all.filter(|s| s.kind == "parrot");
    parrots.map(|s| (s.step, s.at)).collect()
}

/// Whether the parrot was seen at a step of `steps`.
fn there(view: &View, steps: core::ops::Range<u64>) -> bool {
    seen(view).iter().any(|(step, _)| steps.contains(step))
}

#[test]
fn a_parrot_flies_between_places() {
    arena()
        .console(2, "summon minecraft:parrot 4.5 64 0.5")
        .steps(300)
        .assert(|view| {
            let path = seen(view);
            let high = path.iter().any(|(_, at)| at[1] > 65.0);
            let away = |at: &[f64; 3]| (at[0] - 4.5).hypot(at[2] - 0.5) > 3.0;
            assert!(high && path.iter().any(|(_, at)| away(at)), "{path:?}");
        });
}

/// Tames a caged parrot with seeds, clicks it `more` times and walks far off. Whether it came
/// after her.
fn comes_after(more: u64) -> bool {
    let mut scenario = arena()
        .console(2, "fill 2 64 -1 4 66 1 minecraft:glass")
        .console(2, "fill 3 64 0 3 65 0 minecraft:air")
        .console(2, "give alice minecraft:wheat_seeds 64")
        .console(3, "summon minecraft:parrot 3.5 64 0.5");
    let clicks = 60 + more;
    for click in 0..clicks {
        scenario = scenario.at(20 + 5 * click, "alice", Action::UseEntity("parrot".into()));
    }
    let mut came = false;
    scenario
        .console(400, "fill 2 64 -1 4 66 1 minecraft:air")
        .console(400, "tp alice 24.5 64 0.5")
        .steps(480)
        .assert(|view| {
            let path = seen(view);
            came = path.iter().any(|(step, at)| *step > 400 && at[0] > 12.0);
        });
    came
}

#[test]
fn seeds_tame_a_parrot_that_then_sits_on_command_and_follows() {
    // Each click of its owner turns sitting on or off, so one more changes what it does.
    assert_ne!(comes_after(0), comes_after(1));
}

#[test]
fn a_cookie_kills_a_parrot() {
    arena()
        .console(2, "give alice minecraft:cookie")
        .console(3, "summon minecraft:parrot 2.5 64 0.5")
        .at(20, "alice", Action::UseEntity("parrot".into()))
        .steps(100)
        .assert(|view| {
            assert!(there(view, 10..20), "{:?}", seen(view));
            assert!(!there(view, 60..101), "{:?}", seen(view));
        });
}

#[test]
fn a_parrot_stays_by_a_playing_jukebox() {
    arena()
        .console(1, "setblock 6 64 0 minecraft:jukebox")
        .console(1, "fill 4 64 -2 8 67 2 minecraft:glass hollow")
        .console(1, "setblock 6 64 0 minecraft:jukebox")
        .console(2, "give alice minecraft:music_disc_cat")
        .console(3, "summon minecraft:parrot 6.5 65 0.5")
        .at(20, "alice", Action::Use(6, 64, 0, Face::Up))
        .steps(100)
        .assert(|view| {
            let played = view.log().of_kind("level-event");
            assert!(
                played.iter().any(|o| o.value.starts_with("1010 ")),
                "{played:?}"
            );
            let near = |at: &[f64; 3]| (at[0] - 6.5).hypot(at[2] - 0.5) < 3.0;
            assert!(
                seen(view).iter().any(|(s, at)| *s > 25 && near(at)),
                "{:?}",
                seen(view)
            );
        });
}

/// Puts a standing parrot of `alice` where she walks into it, so that it is on her shoulder.
fn shouldered() -> Scenario {
    let data = format!("{{Owner:[I;{ALICE}],Sitting:0b}}");
    arena()
        .console(2, &format!("summon minecraft:parrot 2.5 64 0.5 {data}"))
        .console(20, "tp alice @e[type=parrot,limit=1]")
}

#[test]
fn a_parrot_gets_onto_its_owners_shoulder_and_off_again() {
    shouldered()
        // A hop: the fall shakes it off.
        .at(100, "alice", Action::MoveTo(0.5, 65.2, 0.5))
        .at(101, "alice", Action::MoveTo(0.5, 64.0, 0.5))
        .steps(140)
        .assert(|view| {
            assert!(!there(view, 60..100), "{:?}", seen(view));
            assert!(there(view, 110..141), "{:?}", seen(view));
        });
}

#[test]
fn a_parrot_stays_on_the_shoulder_through_a_rejoin() {
    shouldered()
        .keep_players()
        .at(80, "alice", Action::Leave)
        .at(90, "alice", Action::Join)
        .at(130, "alice", Action::MoveTo(0.5, 65.2, 0.5))
        .at(131, "alice", Action::MoveTo(0.5, 64.0, 0.5))
        .steps(170)
        .assert(|view| {
            assert!(!there(view, 95..130), "{:?}", seen(view));
            assert!(there(view, 140..171), "{:?}", seen(view));
        });
}

#[test]
fn a_parrot_that_is_turned_off_stands_still() {
    arena()
        .without("fallow:mobs/parrot")
        .console(2, "summon minecraft:parrot 4.5 64 0.5")
        .steps(100)
        .assert(|view| {
            let path = seen(view);
            assert!(!path.is_empty(), "no parrot was seen");
            let still = |at: &[f64; 3]| (at[0] - 4.5).abs() < 0.1 && (at[2] - 0.5).abs() < 0.1;
            assert!(path.iter().all(|(_, at)| still(at)), "{path:?}");
        });
}
