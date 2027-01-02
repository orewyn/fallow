//! What a player sees of silverfish and infested blocks in a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// The arena at midnight with `alice` in survival.
fn night() -> Scenario {
    watched()
        .console(1, "gamemode survival alice")
        .console(1, "difficulty easy")
        .console(1, "time set midnight")
        .console(1, "gamerule spawn_mobs false")
}

/// The silverfish among what `alice` sees.
fn silverfish(seen: &[Sighting]) -> impl Iterator<Item = &Sighting> {
    seen.iter().filter(|s| s.kind == "silverfish")
}

#[test]
fn a_silverfish_comes_out_of_a_broken_infested_block_and_bites() {
    night()
        .console(1, "setblock 2 64 0 minecraft:infested_stone")
        .at(10, "alice", Action::StartDig(2, 64, 0))
        .at(100, "alice", Action::FinishDig(2, 64, 0))
        .steps(320)
        .assert(|view| {
            let said = view.messages("alice");
            let seen = view.entities("alice");
            assert!(silverfish(&seen).next().is_some(), "{seen:?}");
            let bit = |l: &&str| l.contains("death.attack.mob(alice,Silverfish)");
            assert!(said.iter().any(bit), "{said:?}");
        });
}

#[test]
fn a_hurt_silverfish_wakes_those_in_the_blocks_around_it() {
    night()
        // The command `damage` is its.
        .sibling("fallow-commands")
        .console(1, "gamemode creative alice")
        // A floor that no silverfish can hide in.
        .console(1, "fill -8 63 -8 16 63 8 minecraft:oak_planks")
        .console(2, "summon minecraft:silverfish 6.5 64 0.5")
        .console(3, "fill 5 66 -3 7 66 3 minecraft:infested_stone")
        .console(
            20,
            "damage @e[type=silverfish,limit=1] 1 minecraft:mob_attack by alice",
        )
        .steps(200)
        .assert(|view| {
            let seen = view.entities("alice");
            let mut steps: Vec<u64> = silverfish(&seen).map(|s| s.step).collect();
            steps.sort_unstable();
            let together = steps.windows(2).any(|w| w[0] == w[1]);
            assert!(together, "{:?} {seen:?}", view.messages("alice"));
        });
}

#[test]
fn a_silverfish_left_alone_goes_into_stone() {
    night()
        .console(1, "gamemode creative alice")
        .console(1, "fill 4 63 -8 12 63 8 minecraft:stone")
        .console(2, "summon minecraft:silverfish 8.5 64 0.5")
        .steps(400)
        .console(401, "execute if block 8 63 0 minecraft:infested_stone")
        .assert(|view| {
            let seen = view.entities("alice");
            let last = silverfish(&seen).map(|s| s.step).max();
            assert!(last.is_some_and(|step| step < 390), "{seen:?}");
        });
}
