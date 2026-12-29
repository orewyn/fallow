//! What a player sees of the hives that `fallow:mobs` runs.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// The arena with the hives of the plugin in place of Orewyn's.
fn apiary() -> Scenario {
    watched()
        .without("vanilla:hives")
        .setting("fallow:mobs", "hives", "true")
}

/// The first block that alice read.
fn read(view: &View) -> String {
    view.blocks("alice")
        .first()
        .map_or_else(String::new, |b| (*b).to_owned())
}

/// A hive as Orewyn and vanilla save it, with a bee whose time is nearly over.
#[test]
fn a_saved_bee_comes_out_and_leaves_its_honey() {
    apiary()
        .console(
            1,
            "setblock 4 65 -2 minecraft:beehive[facing=south]{bees:[{entity_data:\
             {id:\"minecraft:bee\",HasNectar:1b},ticks_in_hive:2390,min_ticks_in_hive:2400}]}",
        )
        .observe_block(80, "alice", 4, 65, -2)
        .steps(85)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(seen.iter().any(|s| s.kind == "bee"), "{seen:?}");
            let hive = read(view);
            assert!(hive.contains("honey_level=1"), "{hive}");
        });
}

#[test]
fn a_bee_goes_into_a_hive_of_the_plugin() {
    const LAST: u64 = 1_500;
    apiary()
        .console(1, "setblock 4 64 4 minecraft:poppy")
        .console(1, "setblock 4 65 -2 minecraft:beehive[facing=south]")
        .console(2, "summon minecraft:bee 4.5 65 3.5")
        .steps(LAST)
        .assert(|view| {
            // Orewyn takes no bee in, so one that is gone was taken by the plugin.
            let bees = view.entities("alice");
            let last = bees
                .iter()
                .filter(|s| s.kind == "bee")
                .map(|s| s.step)
                .max();
            assert!(last.is_some_and(|step| step < LAST), "{last:?}");
        });
}

#[test]
fn shears_cut_the_combs_out_of_a_full_hive() {
    apiary()
        .console(1, "gamemode survival alice")
        .console(1, "give alice minecraft:shears")
        .console(
            1,
            "setblock 2 64 0 minecraft:bee_nest[facing=west,honey_level=5]",
        )
        .at(10, "alice", Action::Use(2, 64, 0, Face::West))
        .observe_block(20, "alice", 2, 64, 0)
        .steps(25)
        .assert(|view| {
            let nest = read(view);
            assert!(nest.contains("honey_level=0"), "{nest}");
            let seen = view.entities("alice");
            assert!(seen.iter().any(|s| s.kind == "item"), "{seen:?}");
        });
}

/// The arena with a full hive at 2 64 0 and a dispenser with `item` that faces it, which gets
/// its signal at step 5.
fn dispensing(item: &str) -> Scenario {
    apiary()
        .console(
            1,
            "setblock 2 64 0 minecraft:bee_nest[facing=west,honey_level=5]",
        )
        .console(
            1,
            &format!(
                "setblock 2 64 1 minecraft:dispenser[facing=north]{{Items:[{{Slot:0b,\
                 id:\"minecraft:{item}\",count:1}}]}}"
            ),
        )
        .console(5, "setblock 2 64 2 minecraft:redstone_block")
        .observe_block(20, "alice", 2, 64, 0)
}

#[test]
fn a_dispenser_cuts_the_combs_out_of_a_full_hive() {
    dispensing("shears").steps(25).assert(|view| {
        let nest = read(view);
        assert!(nest.contains("honey_level=0"), "{nest}");
        let seen = view.entities("alice");
        assert!(seen.iter().any(|s| s.kind == "item"), "{seen:?}");
    });
}

#[test]
fn a_dispenser_takes_the_honey_of_a_full_hive_with_a_bottle() {
    dispensing("glass_bottle")
        // Alice opens the dispenser, which shows what it holds now.
        .at(15, "alice", Action::Use(2, 64, 1, Face::Up))
        .steps(25)
        .assert(|view| {
            let nest = read(view);
            assert!(nest.contains("honey_level=0"), "{nest}");
            let shown = view.log().of_kind("inventory");
            // The client gets item numbers: 1559 is `honey_bottle` in the vanilla data.
            let honey = shown
                .iter()
                .any(|o| o.value.contains("item: 1559, count: 1"));
            assert!(honey, "{shown:?}");
        });
}
