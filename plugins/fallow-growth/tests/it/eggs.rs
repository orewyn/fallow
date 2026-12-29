//! Eggs on an instance with the plugin: they hatch into young that a player sees, and break
//! under what is on them.

use orewyn::test::prelude::*;

fn egg_arena() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4)
        .watch_entities("alice")
}

/// How many entities of a type the player saw at once, at most.
fn most(view: &View, kind: &str) -> usize {
    let seen = view.entities("alice");
    let at = |step| {
        seen.iter()
            .filter(|e| e.step == step && e.kind == kind)
            .count()
    };
    seen.iter().map(|e| at(e.step)).max().unwrap_or(0)
}

/// What the player saw of the block at `at`, in order.
fn block_at(view: &View, at: &str) -> String {
    let seen = view.blocks("alice");
    let ours: Vec<&str> = seen
        .iter()
        .filter_map(|b| b.strip_prefix(at))
        .map(str::trim)
        .collect();
    ours.join(" ")
}

// ponytail: the client sees neither the age nor the home of a turtle, and the instance has no
// `/data` to ask for them. Upgrade path: ask with `/data get` once a part has it.
#[test]
fn turtle_eggs_hatch_before_dawn_into_a_turtle_each() {
    egg_arena()
        .console(1, "gamerule advance_time false")
        .console(1, "time set 21100")
        .console(1, "setblock 3 63 0 minecraft:sand")
        .console(1, "setblock 3 64 0 minecraft:turtle_egg[eggs=3]")
        .console(2, "gamerule random_tick_speed 4096")
        .observe_block(40, "alice", 3, 64, 0)
        .steps(42)
        .assert(|view| {
            assert_eq!(block_at(view, "3,64,0"), "minecraft:air");
            assert_eq!(most(view, "turtle"), 3);
        });
}

#[test]
fn turtle_eggs_break_under_players_and_under_mobs_that_may_grief() {
    egg_arena()
        .console(1, "gamerule mob_griefing false")
        // A pen that keeps the pig on its egg.
        .console(1, "fill 3 64 -1 5 65 1 minecraft:glass hollow")
        .console(2, "fill 4 64 0 4 65 0 minecraft:air")
        .console(2, "setblock 4 64 0 minecraft:turtle_egg")
        .console(2, "setblock -4 64 0 minecraft:turtle_egg")
        .console(3, "summon minecraft:pig 4.5 65 0.5")
        .at(4, "alice", Action::MoveTo(-3.5, 64.4375, 0.5))
        .observe_block(400, "alice", 4, 64, 0)
        .observe_block(400, "alice", -4, 64, 0)
        .console(402, "gamerule mob_griefing true")
        .observe_block(800, "alice", 4, 64, 0)
        .steps(802)
        .assert(|view| {
            assert_eq!(block_at(view, "-4,64,0"), "minecraft:air");
            let pig = block_at(view, "4,64,0");
            assert!(pig.starts_with("minecraft:turtle_egg"), "{pig}");
            assert!(pig.ends_with("minecraft:air"), "{pig}");
        });
}

#[test]
fn a_sniffer_egg_hatches_faster_on_moss_and_frogspawn_into_tadpoles() {
    egg_arena()
        .console(1, "setblock 3 63 0 minecraft:moss_block")
        // The last of three stages, so that only one of them is waited for.
        .console(1, "setblock 3 64 0 minecraft:sniffer_egg[hatch=2]")
        .console(1, "setblock -3 64 0 minecraft:sniffer_egg[hatch=2]")
        // Sixteen, so that one of them is surely among the first to hatch.
        .console(1, "fill -2 63 3 1 63 6 minecraft:water")
        .console(2, "fill -2 64 3 1 64 6 minecraft:frogspawn")
        .observe_block(2400, "alice", 3, 64, 0)
        .observe_block(2400, "alice", -3, 64, 0)
        .steps(2402)
        .assert(|view| {
            assert_eq!(block_at(view, "3,64,0"), "minecraft:air");
            let stone = block_at(view, "-3,64,0");
            assert_eq!(stone, "minecraft:sniffer_egg[hatch=2]");
            assert_eq!(most(view, "sniffer"), 1);
            assert!(most(view, "tadpole") >= 2);
        });
}
