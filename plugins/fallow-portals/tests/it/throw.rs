//! What a player sees of a thrown eye of ender: it flies towards the stronghold of the seed,
//! then drops or shatters, and with no stronghold to be found it stays in the hand.

use orewyn::test::prelude::*;

/// The player has spawned and holds the eye.
const THROW: u64 = 100;
/// Long enough before the throw that a wrong eye would be seen first.
const LOOK_AT_FRAME: u64 = THROW - 40;
/// The search is answered and the 81 ticks of the flight are over.
const DONE: u64 = THROW + 160;

fn thrower() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .sibling("fallow-commands")
        .sibling("fallow-example-explorer")
        .player("alice")
        .watch_entities("alice")
        .console(10, "give alice minecraft:ender_eye 1")
        // Spawn may be inside the ground, which must not kill her before the eye is thrown.
        .console(11, "effect give alice minecraft:resistance infinite 4")
        .at(THROW, "alice", Action::UseItem(0.0, 0.0))
}

fn seen<'a>(view: &'a View, kind: &str) -> Vec<&'a str> {
    let log = view.log().of_kind(kind);
    log.iter().map(|o| o.value.as_str()).collect()
}

/// What her inventory showed, in order.
fn held(view: &View) -> Vec<&str> {
    seen(view, "inventory")
}

#[test]
fn an_eye_flies_towards_the_stronghold_and_ends() {
    thrower()
        .sibling("fallow-world-gen")
        .generator("fallow:world-gen")
        .physics()
        // Spawn is inside the ground of this seed: she throws from the sky above it.
        .console(20, "tp alice 0.5 200 0.5")
        // A look at a frame of an end portal throws nothing.
        .console(30, "setblock 0 200 1 minecraft:end_portal_frame")
        .at(LOOK_AT_FRAME, "alice", Action::UseItem(0.0, 60.0))
        .steps(DONE)
        .assert(|view| {
            let entities = view.entities("alice");
            let eye: Vec<_> = entities
                .iter()
                .filter(|s| s.kind == "eye_of_ender")
                .collect();
            let [first, .., last] = eye.as_slice() else {
                panic!("no eye flew: {entities:?}");
            };
            assert!(first.step >= THROW, "thrown at the frame: {first:?}");
            assert!(last.step < DONE - 5, "the eye never ended: {last:?}");
            assert!(last.at[1] > first.at[1] + 3.0, "{first:?} {last:?}");
            let flown = (last.at[0] - first.at[0]).hypot(last.at[2] - first.at[2]);
            assert!(flown > 4.0, "{first:?} {last:?}");
            let dropped = entities.iter().any(|s| s.kind == "item");
            let shattered = seen(view, "level-event")
                .iter()
                .any(|e| e.starts_with("2003 "));
            assert!(dropped != shattered, "{dropped} {shattered}");
            assert_eq!(held(view).last(), Some(&"0 []"), "the eye was not taken");
            let sounds = seen(view, "sound");
            assert!(
                sounds.iter().any(|s| s.contains("ender_eye.launch")),
                "{sounds:?}"
            );
            assert!(
                sounds.iter().any(|s| s.contains("ender_eye.death")),
                "{sounds:?}"
            );
            let done = seen(view, "advancements");
            assert!(
                done.iter().any(|a| a.contains("example:follow_the_eye")),
                "{done:?}"
            );
        });
}

#[test]
fn a_shattered_eye_plays_the_level_event_of_vanilla() {
    // One eye in five shatters, so of 30 eyes some do.
    const EYES_THROWN: u64 = 30;
    let mut scenario = thrower()
        .sibling("fallow-world-gen")
        .generator("fallow:world-gen")
        .physics()
        .console(20, "tp alice 0.5 200 0.5")
        .console(21, "give alice minecraft:ender_eye 29");
    for throw in 1..EYES_THROWN {
        scenario = scenario.at(THROW + throw * 10, "alice", Action::UseItem(0.0, 0.0));
    }
    scenario.steps(DONE + EYES_THROWN * 10).assert(|view| {
        let played = seen(view, "level-event");
        assert!(
            played.iter().any(|e| e.starts_with("2003 0 at ")),
            "{played:?}"
        );
    });
}

#[test]
fn an_eye_stays_in_the_hand_where_no_stronghold_is() {
    thrower().arena().steps(THROW + 40).assert(|view| {
        let entities = view.entities("alice");
        assert!(entities.is_empty(), "{entities:?}");
        let held = held(view);
        assert!(
            held.last().is_some_and(|i| i.contains("count: 1")),
            "{held:?}"
        );
        let done = seen(view, "advancements");
        assert!(
            !done.iter().any(|a| a.contains("example:follow_the_eye")),
            "{done:?}"
        );
    });
}
