//! What a burning projectile does to the block that it hits.

use orewyn::test::prelude::*;

/// `block`, which a dispenser then throws `item` at.
fn shot(block: &str, item: &str) -> Scenario {
    let dispenser = format!(
        "setblock 2 64 0 minecraft:dispenser[facing=east]{{Items:[{{Slot:0b,id:\"minecraft:{item}\",count:1}}]}}"
    );
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "gamerule random_tick_speed 0")
        .console(1, &format!("setblock 3 64 0 minecraft:{block}"))
        .console(3, &dispenser)
        .console(5, "setblock 1 64 0 minecraft:redstone_block")
        .observe_block(40, "alice", 3, 64, 0)
        .steps(42)
}

fn leaves(block: &str, item: &str, then: &'static str) {
    shot(block, item).assert(move |view| {
        let seen = view.blocks("alice").join(" ");
        assert!(seen.contains(then), "{seen}");
    });
}

#[test]
fn a_fire_charge_primes_tnt() {
    leaves("tnt", "fire_charge", "3,64,0 minecraft:air");
}

#[test]
fn a_snowball_leaves_tnt() {
    leaves("tnt", "snowball", "3,64,0 minecraft:tnt");
}

#[test]
fn a_fire_charge_lights_a_candle_cake() {
    leaves("candle_cake", "fire_charge", "candle_cake[lit=true]");
}
