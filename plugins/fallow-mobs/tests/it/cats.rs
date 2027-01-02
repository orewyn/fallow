//! What a player sees of the cats and ocelots of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// The UUID of `alice`, who joins without an account, as the `Owner` of a tamed animal.
const ALICE: &str = "1089854291,-1535495186,-1309222130,551476948";

/// `alice` in survival on the arena.
fn arena() -> Scenario {
    watched().console(1, "gamemode survival alice")
}

/// Summons a standing cat of `alice` at `x y z`, with `more` in its data.
fn owned(scenario: Scenario, at: &str, more: &str) -> Scenario {
    let data = format!("{{Owner:[I;{ALICE}],Sitting:0b{more}}}");
    scenario.console(2, &format!("summon minecraft:cat {at} {data}"))
}

/// Where the cat was at the last step up to `step` in which `alice` saw it. Not a number
/// if she never did.
fn cat_at(view: &View, step: u64) -> [f64; 3] {
    let seen = view.entities("alice");
    let last = seen
        .iter()
        .rev()
        .find(|s| s.kind == "cat" && s.step <= step);
    last.map_or([f64::NAN; 3], |s| s.at)
}

/// Offers `fish` to a wild cat many times, then has her walk away, order it once with an empty
/// hand, and walk away again. A tamed cat follows one of the two times and sits the other, which
/// says which try tamed it no matter.
fn tames_with(fish: &str) {
    let mut scenario = arena()
        .console(2, &format!("give alice {fish} 64"))
        .console(3, "summon minecraft:cat 2.5 64 0.5");
    for step in (20..400).step_by(20) {
        scenario = scenario.at(step, "alice", Action::UseEntity("cat".into()));
    }
    scenario
        .console(420, "clear alice")
        .console(430, "tp alice 24.5 64 0.5")
        .console(560, "tp alice @e[type=cat,limit=1]")
        .at(600, "alice", Action::UseEntity("cat".into()))
        .console(620, "tp alice 24.5 64 36.5")
        .steps(760)
        .assert(|view| {
            let first = cat_at(view, 550)[0] > 12.0;
            // Farther than a cat strolls from where it sat.
            let second = cat_at(view, 750)[2] > 25.0;
            assert!(first != second, "{:?}", view.entities("alice"));
        });
}

#[test]
fn cod_tames_a_cat_that_then_sits_on_command_and_follows() {
    tames_with("minecraft:cod");
}

#[test]
fn salmon_tames_a_cat_too() {
    tames_with("minecraft:salmon");
}

#[test]
fn two_cats_in_love_have_a_kitten() {
    let pair = owned(arena(), "4.5 64 0.5", ",InLove:600");
    owned(pair, "4.5 64 2.5", ",InLove:600")
        .steps(200)
        .assert(|view| {
            let seen = view.entities("alice");
            let cats = |step| {
                let at = seen.iter().filter(|s| s.kind == "cat" && s.step == step);
                at.count()
            };
            assert!(seen.iter().any(|s| cats(s.step) >= 3), "{seen:?}");
        });
}

#[test]
fn a_wild_cat_keeps_away_from_a_player() {
    arena()
        .console(2, "summon minecraft:cat 4.5 64 0.5")
        .steps(200)
        .assert(|view| {
            let seen = view.entities("alice");
            let away = |s: &Sighting| s.kind == "cat" && s.at[0].hypot(s.at[2]) > 9.0;
            assert!(seen.iter().any(away), "{seen:?}");
        });
}

#[test]
fn a_cat_brings_a_gift_in_the_morning() {
    // Five cats, each of which brings one on 7 mornings in 10.
    // Orewyn puts no player to bed and skips no night: `fallow:daylight` does.
    let mut scenario = arena()
        .sibling("fallow-daylight")
        .console(
            1,
            "setblock 2 64 0 minecraft:red_bed[part=foot,facing=east]",
        )
        .console(
            1,
            "setblock 3 64 0 minecraft:red_bed[part=head,facing=east]",
        )
        .console(1, "time set night");
    for z in 1..=5 {
        scenario = owned(scenario, &format!("0.5 64 {z}.5"), "");
    }
    scenario
        .at(20, "alice", Action::Use(3, 64, 0, Face::Up))
        .steps(300)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(seen.iter().any(|s| s.kind == "item"), "{seen:?}");
        });
}

#[test]
fn an_ocelot_that_came_to_trust_a_player_lets_them_come_near() {
    let mut scenario = arena()
        .console(2, "give alice minecraft:cod 64")
        .console(3, "summon minecraft:ocelot 2.5 64 0.5");
    for step in (20..400).step_by(20) {
        scenario = scenario.at(step, "alice", Action::UseEntity("ocelot".into()));
    }
    scenario
        .console(420, "clear alice")
        .console(430, "tp alice @e[type=ocelot,limit=1]")
        .steps(470)
        .assert(|view| {
            let seen = view.entities("alice");
            let at = |step| {
                let found = seen
                    .iter()
                    .rev()
                    .find(|s| s.kind == "ocelot" && s.step <= step);
                found.map(|s| s.at)
            };
            let (Some(before), Some(after)) = (at(430), at(469)) else {
                panic!("no ocelot: {seen:?}");
            };
            let far = (after[0] - before[0]).hypot(after[2] - before[2]);
            assert!(far < 5.0, "it ran {far}: {seen:?}");
        });
}

#[test]
fn a_cat_that_is_turned_off_stands_still() {
    arena()
        .without("fallow:mobs/cat")
        .console(2, "summon minecraft:cat 4.5 64 0.5")
        .steps(100)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(!seen.is_empty(), "no cat was seen");
            let still = |s: &Sighting| (s.at[0] - 4.5).abs() < 0.1 && (s.at[2] - 0.5).abs() < 0.1;
            assert!(seen.iter().all(still), "{seen:?}");
        });
}

#[test]
fn its_owner_heals_a_hurt_cat_with_fish_and_dyes_its_collar() {
    let command = |line: &str| Action::Command(line.into());
    // `alice` is an operator, to ask what the cat and they themselves have.
    owned(arena().sibling("fallow-commands"), "2.5 64 0.5", "")
        .operator("alice", 2)
        .console(3, "damage @e[type=cat,limit=1] 6")
        .console(4, "give alice cod")
        .at(20, "alice", Action::UseEntity("cat".into()))
        .at(
            28,
            "alice",
            command("data get entity @e[type=cat,limit=1] Health"),
        )
        .console(30, "clear alice")
        .console(31, "give alice blue_dye")
        .at(40, "alice", Action::UseEntity("cat".into()))
        // Counts the dye that is left. The harness does not show the colour of the collar.
        .at(50, "alice", command("clear alice blue_dye 0"))
        .steps(60)
        .assert(|view| {
            let heard = view.messages("alice").join("\n");
            // A cod gives 2 of the 6 back: 4 are left of 10 before it.
            assert!(
                heard.contains("entity data: [gold]6.0") && heard.contains("No items were found"),
                "{heard}"
            );
        });
}
