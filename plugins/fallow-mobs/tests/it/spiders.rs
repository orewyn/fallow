//! What a player sees of the spiders of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// The arena with `alice` in survival on hard, at the time `time`.
fn arena(time: &str) -> Scenario {
    watched()
        .console(1, "gamemode survival alice")
        .console(1, "difficulty hard")
        .console(1, &format!("time set {time}"))
        .console(1, "gamerule spawn_mobs false")
}

fn bitten(view: &View) -> bool {
    let said = view.messages("alice");
    said.iter()
        .any(|l| l.contains("death.attack.mob(alice,Spider)"))
}

#[test]
fn a_spider_climbs_a_wall_and_bites_the_player_on_it() {
    arena("midnight")
        .console(1, "fill 4 64 -3 6 67 3 minecraft:stone")
        .console(1, "tp alice 6.7 68 0.5")
        .console(2, "summon minecraft:spider 12.5 64 0.5")
        .steps(600)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(
                seen.iter().any(|s| s.kind == "spider" && s.at[1] >= 67.9),
                "{seen:?}"
            );
            assert!(bitten(view), "{:?} {seen:?}", view.messages("alice"));
        });
}

#[test]
fn a_spider_leaps_at_a_player_and_bites_them_in_the_dark() {
    arena("midnight")
        .console(2, "summon minecraft:spider 7.5 64 0.5")
        .steps(500)
        .assert(|view| {
            let seen = view.entities("alice");
            // Nothing else takes it off a flat floor.
            assert!(
                seen.iter().any(|s| s.kind == "spider" && s.at[1] > 64.2),
                "{seen:?}"
            );
            assert!(bitten(view), "{:?} {seen:?}", view.messages("alice"));
        });
}

#[test]
fn a_spider_leaves_a_player_alone_by_day() {
    arena("noon")
        .console(2, "summon minecraft:spider 3.5 64 0.5")
        .steps(500)
        .assert(|view| {
            assert!(!bitten(view), "{:?}", view.messages("alice"));
        });
}

#[test]
fn a_spider_that_is_hit_by_day_bites_back() {
    arena("noon")
        .sibling("fallow-commands")
        // One bite is enough.
        .console(2, "damage alice 19")
        .console(2, "give alice minecraft:snowball")
        .console(3, "summon minecraft:spider 3.5 64 0.5")
        // East and down, at the spider.
        .at(6, "alice", Action::UseItem(-90.0, 20.0))
        .steps(200)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(bitten(view), "{:?} {seen:?}", view.messages("alice"));
        });
}

/// Whether a cave spider that bites on `difficulty` leaves `alice` poisoned.
fn poisons(difficulty: &str, poisoned: bool) {
    watched()
        .operator("alice", 2)
        .console(1, "gamemode survival alice")
        .console(1, &format!("difficulty {difficulty}"))
        .console(1, "time set midnight")
        .console(1, "gamerule spawn_mobs false")
        // Alice lives through the bites.
        .console(1, "effect give alice minecraft:resistance infinite 3")
        .console(2, "summon minecraft:cave_spider 3.5 64 0.5")
        .at(
            100,
            "alice",
            Action::Command("effect clear alice minecraft:poison".into()),
        )
        .steps(105)
        .assert(move |view| {
            let said = view.messages("alice");
            let had = said.iter().any(|m| m.starts_with("Removed effect"));
            assert_eq!(had, poisoned, "{said:?}");
        });
}

#[test]
fn a_cave_spider_poisons_on_hard() {
    poisons("hard", true);
}

#[test]
fn a_cave_spider_does_not_poison_on_easy() {
    poisons("easy", false);
}

#[test]
fn a_spider_jockey_is_a_skeleton_that_rides_its_spider() {
    // `/ride` is a command of the part `fallow-commands`; only one that rides says that it
    // got off.
    watched()
        .setting("fallow:mobs", "spider_jockeys", "1")
        .sibling("fallow-commands")
        .operator("alice", 2)
        .console(2, "summon minecraft:spider 6.5 64 0.5")
        .console(60, "execute as @e[type=skeleton] run ride @s dismount")
        .steps(80)
        .assert(|view| {
            let said = view.messages("alice");
            let off = said.iter().filter(|l| l.contains("stopped riding")).count();
            assert_eq!(off, 1, "{said:?} {:?}", view.entities("alice"));
        });
}
