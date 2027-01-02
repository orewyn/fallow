//! What a player sees of the piglins, brutes and hoglins of a world that names `fallow:mobs`.
//! The arena is an overworld, so a run ends before the 300 ticks after which they turn, but
//! where the test is about that.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// The arena with `alice`, an operator in survival, in a hard world.
fn survival() -> Scenario {
    watched()
        .operator("alice", 2)
        .console(1, "gamemode survival alice")
        .console(1, "difficulty hard")
        .console(1, "gamerule spawn_mobs false")
}

/// `alice` in golden boots, which keep piglins calm. She puts them on by using them.
fn golden() -> Scenario {
    survival()
        .console(1, "give alice minecraft:golden_boots")
        .at(3, "alice", Action::UseItem(0.0, 0.0))
}

/// Whether `alice` was killed by a mob of the name `by`.
fn killed(view: &View, by: &str) -> bool {
    let line = format!("death.attack.mob(alice,{by})");
    view.messages("alice").iter().any(|l| l.contains(&line))
}

fn seen(view: &View, kind: &str) -> Vec<Sighting> {
    let mut all = view.entities("alice");
    all.retain(|s| s.kind == kind);
    all
}

const PIGLIN: &str = "summon minecraft:piglin 6.5 64 0.5 {IsBaby:0b}";

#[test]
fn a_piglin_kills_a_player_who_wears_no_gold() {
    survival().console(2, PIGLIN).steps(90).assert(|view| {
        assert!(killed(view, "Piglin"), "{:?}", view.entities("alice"));
    });
}

#[test]
fn a_piglin_leaves_a_player_in_gold_armor_alone() {
    golden().console(5, PIGLIN).steps(90).assert(|view| {
        assert!(!killed(view, "Piglin"), "{:?}", view.messages("alice"));
    });
}

#[test]
fn a_brute_attacks_a_player_in_gold_armor() {
    golden()
        .console(5, "summon minecraft:piglin_brute 6.5 64 0.5")
        .steps(90)
        .assert(|view| {
            assert!(killed(view, "Piglin Brute"), "{:?}", view.messages("alice"));
        });
}

#[test]
fn a_piglin_that_is_turned_off_attacks_nobody() {
    survival()
        .without("fallow:mobs/piglin")
        .console(2, PIGLIN)
        .steps(90)
        .assert(|view| {
            assert!(!killed(view, "Piglin"), "{:?}", view.messages("alice"));
        });
}

#[test]
fn a_player_who_opens_a_chest_angers_a_piglin() {
    golden()
        .console(1, "setblock 1 64 0 minecraft:chest")
        .console(5, PIGLIN)
        .at(10, "alice", Action::Use(1, 64, 0, Face::Up))
        .steps(95)
        .assert(|view| {
            assert!(killed(view, "Piglin"), "{:?}", view.messages("alice"));
        });
}

#[test]
fn a_player_who_mines_gold_angers_a_piglin() {
    golden()
        .console(1, "setblock 1 64 0 minecraft:nether_gold_ore")
        // After the boots are on, so that it goes into her hand.
        .console(5, "give alice minecraft:netherite_pickaxe")
        .console(5, PIGLIN)
        .at(10, "alice", Action::StartDig(1, 64, 0))
        .at(20, "alice", Action::FinishDig(1, 64, 0))
        .steps(95)
        .assert(|view| {
            assert!(killed(view, "Piglin"), "{:?}", view.messages("alice"));
        });
}

/// How many items `alice` had when she cleared her inventory.
fn cleared(view: &View) -> u32 {
    let said = view.messages("alice");
    let removed = said.iter().find_map(|l| {
        let (_, rest) = l.split_once("Removed ")?;
        rest.split(' ').next()?.parse().ok()
    });
    removed.unwrap_or(0)
}

#[test]
fn a_piglin_gives_something_for_a_gold_ingot_that_it_picks_up() {
    golden()
        .console(5, "summon minecraft:piglin 4.5 64 0.5 {IsBaby:0b}")
        // A broken barrel leaves the ingot on the ground.
        .console(
            6,
            "setblock 3 64 0 minecraft:barrel{Items:[{Slot:0b,id:\"minecraft:gold_ingot\",count:1}]}",
        )
        .console(7, "setblock 3 64 0 minecraft:air destroy")
        .at(80, "alice", Action::Command("clear alice".into()))
        .steps(85)
        .assert(|view| {
            // The boots, and what the piglin threw.
            assert!(cleared(view) > 1, "{:?}", view.messages("alice"));
        });
}

#[test]
fn a_piglin_takes_a_gold_ingot_from_the_hand_and_gives_something_for_it() {
    golden()
        .console(5, "give alice minecraft:gold_ingot")
        .console(5, "summon minecraft:piglin 2.5 64 0.5 {IsBaby:0b}")
        .at(10, "alice", Action::UseEntity("piglin".into()))
        .at(80, "alice", Action::Command("clear alice".into()))
        .steps(85)
        .assert(|view| {
            let said = view.messages("alice");
            // The boots, and what the piglin threw: the ingot is gone.
            assert!(cleared(view) > 1, "{said:?}");
        });
}

#[test]
fn a_piglin_runs_from_soul_fire() {
    watched()
        .console(1, "setblock 8 64 0 minecraft:soul_torch")
        .console(2, "summon minecraft:piglin 7.5 64 0.5 {IsBaby:0b}")
        .steps(80)
        .assert(|view| {
            let piglins = seen(view, "piglin");
            let far = |s: &Sighting| (s.at[0] - 8.5).hypot(s.at[2] - 0.5) > 5.0;
            assert!(piglins.iter().any(far), "{piglins:?}");
        });
}

#[test]
fn piglins_hunt_a_hoglin() {
    watched()
        .console(2, "summon minecraft:hoglin 4.5 64 4.5")
        .console(2, "summon minecraft:piglin 6.5 64 4.5 {IsBaby:0b}")
        .console(2, "summon minecraft:piglin 4.5 64 6.5 {IsBaby:0b}")
        .console(2, "summon minecraft:piglin 2.5 64 4.5 {IsBaby:0b}")
        .steps(95)
        .assert(|view| {
            let alive = seen(view, "hoglin").iter().any(|s| s.step == 95);
            assert!(!alive, "{:?}", view.entities("alice"));
        });
}

#[test]
fn piglins_and_hoglins_turn_outside_the_nether() {
    watched()
        // A grown piglin would hunt the hoglin, and a wall keeps them apart.
        .console(1, "fill 0 64 -8 0 67 8 minecraft:glass")
        .console(2, "summon minecraft:piglin 6.5 64 0.5 {IsBaby:1b}")
        .console(2, "summon minecraft:hoglin -6.5 64 0.5")
        .steps(130)
        .assert(|view| {
            assert!(!seen(view, "zombified_piglin").is_empty());
            assert!(!seen(view, "zoglin").is_empty());
        });
}

#[test]
fn a_piglin_does_not_turn_in_the_nether() {
    // An arena is made for an overworld, so the floor is filled.
    Scenario::new()
        .plugin_under_test()
        .mobs("fallow:mobs")
        .player("alice")
        .watch_entities("alice")
        .dimension("orewyn:world", "minecraft:the_nether")
        .console(1, "fill -8 63 -8 8 63 8 minecraft:stone")
        .console(2, PIGLIN)
        .steps(130)
        .assert(|view| {
            let all = view.entities("alice");
            assert!(!seen(view, "piglin").is_empty(), "{all:?}");
            assert!(seen(view, "zombified_piglin").is_empty(), "{all:?}");
        });
}
