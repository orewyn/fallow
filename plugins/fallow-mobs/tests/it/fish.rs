//! What a player sees of the schools of fish and of pufferfish.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// The arena with a pool from `x = 14` to 30.
fn pool() -> Scenario {
    watched().console(1, "fill 14 64 -8 30 66 8 minecraft:water")
}

/// The last place of each entity of `kind`, as the last step saw them.
fn last(view: &View, kind: &str) -> Vec<[f64; 3]> {
    let seen = view.entities("alice");
    let end = seen.iter().map(|s| s.step).max().unwrap_or_default();
    let now = seen.iter().filter(|s| s.kind == kind && s.step == end);
    now.map(|s| s.at).collect()
}

#[test]
fn cod_keep_together() {
    let mut scenario = pool();
    for z in [-6, -2, 2, 6] {
        scenario = scenario.console(3, &format!("summon minecraft:cod 22.5 65 {z}.5"));
    }
    scenario.steps(500).assert(|view| {
        let cod = last(view, "cod");
        assert_eq!(cod.len(), 4, "{cod:?}");
        let apart = |a: &[f64; 3], b: &[f64; 3]| (a[0] - b[0]).hypot(a[2] - b[2]);
        let spread = cod.iter().flat_map(|a| cod.iter().map(|b| apart(a, b)));
        let spread = spread.fold(0.0, f64::max);
        assert!(spread < 8.0, "{spread}: {cod:?}");
    });
}

/// `alice` in survival beside a pufferfish from step 20 to 35, then some blocks off, where
/// she still hears it. Glass keeps it near.
fn beside(scenario: Scenario) -> Scenario {
    let mut scenario = scenario
        .console(1, "fill 17 64 -4 25 67 4 minecraft:glass")
        .console(2, "fill 18 64 -3 24 66 3 minecraft:water")
        .console(1, "gamemode survival alice")
        .console(3, "summon minecraft:pufferfish 21.5 65 0.5");
    for step in 20..35 {
        scenario = scenario.console(step, "tp alice @e[type=pufferfish,limit=1]");
    }
    // Curing her succeeds only when she was poisoned.
    let cure = "execute store success score alice cured run effect clear alice minecraft:poison";
    scenario
        .console(1, "scoreboard objectives add cured dummy")
        .console(35, "tp alice 12.5 64 0.5")
        .console(36, cure)
        .console(37, "execute if score alice cured matches 1 run say poisoned")
        .steps(200)
}

/// The steps in which `alice` heard the sound `name` of a pufferfish.
fn heard(view: &View, name: &str) -> Vec<u64> {
    let name = format!("entity.puffer_fish.{name}");
    let sounds = view.log().of_kind("sound");
    let named = sounds.iter().filter(|o| o.value.contains(&name));
    named.map(|o| o.step).collect()
}

#[test]
fn a_pufferfish_swells_stings_and_calms_down() {
    beside(watched()).assert(|view| {
        let (up, down) = (heard(view, "blow_up"), heard(view, "blow_out"));
        assert_eq!((up.len(), down.len()), (2, 2), "{up:?} {down:?}");
        assert!(!heard(view, "sting").is_empty(), "it did not sting");
        let said = view.messages("alice");
        assert!(said.iter().any(|m| m.contains("Removed effect poison")), "{said:?}");
    });
}

#[test]
fn a_pufferfish_that_is_turned_off_does_not_puff_up() {
    beside(watched().without("fallow:mobs/pufferfish")).assert(|view| {
        assert!(heard(view, "blow_up").is_empty(), "it puffed up");
        assert!(heard(view, "sting").is_empty(), "it stung");
    });
}
