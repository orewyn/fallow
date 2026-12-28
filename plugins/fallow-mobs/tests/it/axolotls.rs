//! What a player sees of the axolotls of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

/// `alice` on the arena.
fn arena() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .mobs("fallow:mobs")
        .player("alice")
        .watch_entities("alice")
}

/// A stone tank east of the player with water from x 5 to 9, and an axolotl in it.
fn tank() -> Scenario {
    arena()
        .console(1, "fill 4 64 -2 10 66 2 minecraft:stone")
        .console(1, "fill 5 64 -1 9 66 1 minecraft:water")
        .console(3, "summon minecraft:axolotl 5.5 64 0.5")
}

/// How many of `kind` the last step that was watched shows.
fn left(seen: &[Sighting], kind: &str, last: u64) -> usize {
    let at_last = seen.iter().filter(|s| s.step == last && s.kind == kind);
    at_last.count()
}

#[test]
fn an_axolotl_hunts_a_fish() {
    tank()
        .console(3, "summon minecraft:cod 8.5 64 0.5")
        .steps(600)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(seen.iter().any(|s| s.kind == "cod"), "no cod was seen");
            assert_eq!(left(&seen, "cod", 599), 0, "the cod lives on");
            assert_eq!(left(&seen, "axolotl", 599), 1, "{seen:?}");
        });
}

#[test]
fn an_axolotl_that_is_turned_off_hunts_nothing() {
    tank()
        .without("fallow:mobs/axolotl")
        .console(3, "summon minecraft:cod 8.5 64 0.5")
        .steps(300)
        .assert(|view| {
            let seen = view.entities("alice");
            assert_eq!(left(&seen, "cod", 299), 1, "{seen:?}");
        });
}

#[test]
fn a_hurt_axolotl_plays_dead_and_heals() {
    // 20 of them, as one in three plays dead, apart so that they do not cram each other. Each
    // has 1 health left after the first hit, so only one that healed lives through the second.
    let hit =
        |damage| format!("execute as @e[type=axolotl] run damage @s {damage} minecraft:mob_attack");
    // orewyn has no `/damage`: fallow's does it.
    let mut scenario = arena()
        .sibling("fallow-commands")
        .console(1, "fill 4 64 -3 15 64 3 minecraft:stone")
        .console(1, "fill 5 64 -2 14 64 2 minecraft:water");
    for x in 5..15 {
        for z in [-1, 1] {
            scenario = scenario.console(3, &format!("summon minecraft:axolotl {x}.5 64 {z}.5"));
        }
    }
    scenario
        .console(20, &hit(13))
        .console(260, &hit(3))
        .steps(320)
        .assert(|view| {
            let seen = view.entities("alice");
            let healed = left(&seen, "axolotl", 319);
            assert!((1..20).contains(&healed), "{healed} lived");
        });
}

#[test]
fn a_player_who_kills_what_an_axolotl_fought_gets_regeneration() {
    tank()
        .sibling("fallow-commands")
        .console(3, "summon minecraft:squid 8.5 64 0.5")
        .operator("alice", 2)
        .at(
            60,
            "alice",
            Action::Command(
                "damage @e[type=squid,limit=1] 20 minecraft:player_attack by @s".into(),
            ),
        )
        .at(
            90,
            "alice",
            Action::Command("effect clear alice minecraft:regeneration".into()),
        )
        .steps(100)
        .assert(|view| {
            let said = view.messages("alice");
            let squid = view.entities("alice");
            let squid = squid.iter().filter(|s| s.kind == "squid").map(|s| s.step);
            assert!(
                said.iter().any(|m| m.starts_with("Removed effect")),
                "{said:?}, a squid until step {:?}",
                squid.max()
            );
        });
}

#[test]
fn an_axolotl_that_is_fed_has_a_baby_with_one_in_love() {
    arena()
        .console(1, "gamemode survival alice")
        .console(2, "give alice minecraft:tropical_fish_bucket")
        .console(3, "summon minecraft:axolotl 4.5 64 0.5 {InLove:600}")
        .console(3, "summon minecraft:axolotl 2.5 64 0.5")
        .at(10, "alice", Action::UseEntity("axolotl".into()))
        .steps(300)
        .assert(|view| {
            let seen = view.entities("alice");
            assert_eq!(left(&seen, "axolotl", 299), 3, "{seen:?}");
        });
}
