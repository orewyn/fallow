//! A conduit with a full frame hurts a hostile mob in water, and no other.

use orewyn::test::Scenario;

/// The conduit, in the middle of a tank of water, with the three rings of its frame or only
/// the two upright ones, which share two blocks and so hold 30.
fn tank(full: bool) -> Scenario {
    let upright = [
        "0 65 -2 0 65 2",
        "0 69 -2 0 69 2",
        "0 66 -2 0 68 -2",
        "0 66 2 0 68 2",
        "-2 65 0 2 65 0",
        "-2 69 0 2 69 0",
        "-2 66 0 -2 68 0",
        "2 66 0 2 68 0",
    ];
    let level = [
        "-2 67 -2 2 67 -2",
        "-2 67 2 2 67 2",
        "-2 67 -1 -2 67 1",
        "2 67 -1 2 67 1",
    ];
    let frame = upright
        .iter()
        .chain(level.iter().filter(|_| full))
        .map(|of| format!("fill {of} minecraft:prismarine"));
    let mut scene = Scenario::new()
        .plugin_under_test()
        .arena()
        // Summoned mobs have their health from the plugin that runs them.
        .sibling("fallow-mobs")
        .mobs("fallow:mobs")
        .player("Ann")
        .watch_entities("Ann")
        .console(1, "fill -5 63 -5 5 71 5 minecraft:glass hollow")
        .console(1, "fill -4 64 -4 4 70 4 minecraft:water")
        .console(1, "setblock 0 67 0 minecraft:conduit");
    for command in frame {
        scene = scene.console(1, &command);
    }
    // Both stay where they are put.
    scene
        .console(
            4,
            "summon minecraft:zombie 3.5 66 0.5 {NoAI:1b,PersistenceRequired:1b}",
        )
        .console(
            4,
            "summon minecraft:cod -3.5 66 0.5 {NoAI:1b,PersistenceRequired:1b}",
        )
        .observe_block_entity(40, "Ann", 0, 67, 0)
        // A zombie dies of five hits, one every 40 ticks of three a step.
        .steps(130)
}

#[test]
fn a_full_conduit_kills_a_zombie_and_leaves_a_cod() {
    tank(true).assert(|view| {
        let held = view.block_entities("Ann");
        assert!(held.iter().any(|e| e.contains("Target")), "{held:?}");
        let sounds = format!("{:?}", view.log().of_kind("sound"));
        assert!(sounds.contains("conduit.attack.target"), "{sounds}");
        let seen = view.entities("Ann");
        let last = |kind: &str| seen.iter().filter(|s| s.kind == kind).map(|s| s.step).max();
        assert!(last("zombie").is_some_and(|step| step < 100), "{seen:?}");
        assert!(last("cod").is_some_and(|step| step > 120), "{seen:?}");
    });
}

#[test]
fn a_conduit_short_of_a_full_frame_hurts_nothing() {
    tank(false).assert(|view| {
        let sounds = format!("{:?}", view.log().of_kind("sound"));
        assert!(!sounds.contains("conduit.attack.target"), "{sounds}");
        let seen = view.entities("Ann");
        let zombie = seen.iter().filter(|s| s.kind == "zombie");
        assert!(zombie.map(|s| s.step).max() > Some(120), "{seen:?}");
    });
}
