//! What a player sees of a golem statue beyond the recorded poses: the golem that an axe wakes,
//! and the honeycomb and axes that leave the pose as it is.

use orewyn::test::prelude::*;

fn set(statue: &str, x: i32, waterlogged: bool) -> String {
    format!(
        "setblock {x} 64 0 minecraft:{statue}[copper_golem_pose=sitting,waterlogged={waterlogged}]"
    )
}

#[test]
fn an_axe_wakes_a_fresh_statue_and_scrapes_or_unwaxes_the_others() {
    let click = |x| Action::Use(x, 64, 0, Face::Up);
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .watch_entities("alice")
        // A random tick would weather a statue.
        .console(1, "gamerule random_tick_speed 0")
        .console(1, &set("copper_golem_statue", 2, true))
        .console(1, &set("exposed_copper_golem_statue", 4, false))
        .console(1, &set("waxed_copper_golem_statue", 6, false))
        .console(2, "give alice minecraft:iron_axe 1");
    for (step, x) in [(4, 2), (6, 4), (8, 6)] {
        scenario = scenario.at(step, "alice", click(x));
    }
    scenario
        .observe_block(12, "alice", 2, 64, 0)
        .observe_block(12, "alice", 4, 64, 0)
        .observe_block(12, "alice", 6, 64, 0)
        .steps(14)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("minecraft:water"), "{seen}");
            assert!(
                seen.contains("minecraft:copper_golem_statue[copper_golem_pose=sitting"),
                "{seen}"
            );
            assert!(!seen.contains("running"), "{seen}");
            let golems = view.entities("alice");
            assert!(golems.iter().any(|e| e.kind == "copper_golem"), "no golem");
        });
}

#[test]
fn honeycomb_waxes_a_statue_without_a_new_pose() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "gamerule random_tick_speed 0")
        .console(1, &set("copper_golem_statue", 2, false))
        .console(2, "give alice minecraft:honeycomb 1")
        .at(4, "alice", Action::Use(2, 64, 0, Face::Up))
        .observe_block(8, "alice", 2, 64, 0)
        .steps(10)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(
                seen.contains("waxed_copper_golem_statue[copper_golem_pose=sitting"),
                "{seen}"
            );
        });
}
