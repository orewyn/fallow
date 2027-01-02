//! What a player sees of trampled farmland, a dried ghast, drips into a cauldron and a plant
//! that loses its head.

use orewyn::test::prelude::*;

fn arena() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4)
        .watch_entities("alice")
        .console(1, "gamerule random_tick_speed 0")
}

/// The last that the player saw of the block at `at`.
fn last(view: &View, at: &str) -> String {
    let seen = view.blocks("alice");
    let ours = seen.iter().rev().find_map(|b| b.strip_prefix(at));
    ours.unwrap_or_default().trim().to_owned()
}

/// A pen of glass over farmland at `x`, in which `mob` falls from four blocks up.
fn dropped_on_farmland(scenario: Scenario, x: i32, mob: &str) -> Scenario {
    let (west, east) = (x - 1, x + 1);
    scenario
        .console(
            1,
            &format!("fill {west} 64 -1 {east} 68 1 minecraft:glass hollow"),
        )
        .console(2, &format!("fill {x} 64 0 {x} 67 0 minecraft:air"))
        .console(
            2,
            &format!("setblock {x} 63 0 minecraft:farmland[moisture=7]"),
        )
        .console(3, &format!("summon minecraft:{mob} {x}.5 67 0.5"))
        .observe_block(60, "alice", x, 63, 0)
}

#[test]
fn a_cow_tramples_farmland_where_it_may_and_a_chicken_never() {
    let scenario = dropped_on_farmland(arena(), 3, "cow");
    dropped_on_farmland(scenario, -4, "chicken")
        .steps(62)
        .assert(|view| {
            assert_eq!(last(view, "3,63,0"), "minecraft:dirt");
            assert_eq!(last(view, "-4,63,0"), "minecraft:farmland[moisture=7]");
        });
}

#[test]
fn a_mob_leaves_farmland_while_mob_griefing_is_off() {
    dropped_on_farmland(arena().console(1, "gamerule mob_griefing false"), 3, "cow")
        .steps(62)
        .assert(|view| {
            assert_eq!(last(view, "3,63,0"), "minecraft:farmland[moisture=7]");
        });
}

#[test]
fn a_player_who_falls_on_farmland_tramples_it() {
    arena()
        .console(1, "gamemode survival alice")
        .console(1, "setblock 3 63 0 minecraft:farmland[moisture=7]")
        .console(2, "tp alice 3.5 68 0.5")
        .at(6, "alice", Action::MoveTo(3.5, 66.0, 0.5))
        .at(7, "alice", Action::MoveTo(3.5, 63.9375, 0.5))
        .observe_block(20, "alice", 3, 63, 0)
        .steps(22)
        .assert(|view| {
            assert_eq!(last(view, "3,63,0"), "minecraft:dirt");
        });
}

#[test]
fn a_soaked_dried_ghast_hatches_and_a_dry_one_dries() {
    // A step of a dried ghast takes 5000 ticks, and one step of the harness 3.
    const LATER: u64 = 1700;
    arena()
        .console(
            1,
            "setblock 3 64 0 minecraft:dried_ghast[waterlogged=true,hydration=3]",
        )
        .console(
            1,
            "setblock -3 64 0 minecraft:dried_ghast[waterlogged=false,hydration=2]",
        )
        .console(2, "gamerule random_tick_speed 4096")
        .console(20, "gamerule random_tick_speed 0")
        .observe_block(LATER, "alice", 3, 64, 0)
        .observe_block(LATER, "alice", -3, 64, 0)
        .steps(LATER + 2)
        .assert(|view| {
            assert_eq!(last(view, "3,64,0"), "minecraft:water[level=0]");
            let dry = last(view, "-3,64,0");
            assert!(dry.contains("hydration=1"), "{dry}");
            let seen = view.entities("alice");
            assert!(seen.iter().any(|e| e.kind == "happy_ghast"), "{seen:?}");
        });
}

#[test]
fn water_drips_fill_a_cauldron_to_the_top() {
    let tip = "minecraft:pointed_dripstone[vertical_direction=down]";
    arena()
        .console(1, "setblock 2 68 0 minecraft:water")
        .console(1, "setblock 2 67 0 minecraft:stone")
        .console(1, &format!("setblock 2 66 0 {tip}"))
        .console(1, "setblock 2 64 0 minecraft:cauldron")
        .console(2, "gamerule random_tick_speed 4096")
        .observe_block(200, "alice", 2, 64, 0)
        .steps(202)
        .assert(|view| {
            assert_eq!(last(view, "2,64,0"), "minecraft:water_cauldron[level=3]");
        });
}

#[test]
fn kelp_without_its_head_gets_a_new_one_and_grows_into_a_plant_again() {
    arena()
        .console(1, "fill 2 64 0 2 67 0 minecraft:water")
        .console(1, "setblock 2 64 0 minecraft:kelp_plant")
        .console(1, "setblock 2 65 0 minecraft:kelp_plant")
        .console(1, "setblock 2 66 0 minecraft:kelp[age=25]")
        .console(3, "setblock 2 66 0 minecraft:water")
        .observe_block(20, "alice", 2, 65, 0)
        .steps(22)
        .assert(|view| {
            let head = last(view, "2,65,0");
            assert!(head.starts_with("minecraft:kelp[age="), "{head}");
        });
}
