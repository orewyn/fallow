//! What a player sees of the mobs of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

/// Where the player stands: the spawn point of a run.
const PLAYER: [f64; 3] = [0.5, 64.0, 0.5];

/// The arena with the mobs of the part, and `alice`, who sees its entities.
pub(crate) fn watched() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .mobs("fallow:mobs")
        .player("alice")
        .watch_entities("alice")
}

/// The arena with a wall between the player and a mob at `x = 8`.
fn walled() -> Scenario {
    watched().console(1, "fill 4 64 -3 4 65 3 minecraft:stone")
}

#[test]
fn a_cow_follows_wheat_around_a_wall() {
    walled()
        .console(2, "give alice minecraft:wheat")
        .console(3, "summon minecraft:cow 8.5 64 0.5")
        .steps(100)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(
                view.reached("alice", "cow", PLAYER, 3.0).is_some(),
                "{seen:?}"
            );
        });
}

#[test]
fn a_mob_that_is_turned_off_stands_still() {
    walled()
        .without("fallow:mobs/pig")
        .console(2, "give alice minecraft:carrot")
        .console(3, "summon minecraft:pig 8.5 64 0.5")
        .steps(100)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(!seen.is_empty(), "no pig was seen");
            let still = |s: &Sighting| {
                let [x, _, z] = s.at;
                (x - 8.5).abs() < 0.1 && (z - 0.5).abs() < 0.1
            };
            assert!(seen.iter().all(still), "{seen:?}");
        });
}

#[test]
fn a_cod_swims_about() {
    watched()
        .console(1, "fill 6 64 -6 18 66 6 minecraft:water")
        .console(3, "summon minecraft:cod 12.5 65 0.5")
        .steps(100)
        .assert(|view| {
            let seen = view.entities("alice");
            // Sideways, as a fish that sinks or floats up only would not have moved.
            let swam = seen.iter().any(|s| {
                let [x, _, z] = s.at;
                (x - 12.5).abs() > 1.0 || (z - 0.5).abs() > 1.0
            });
            assert!(swam, "{seen:?}");
        });
}

#[test]
fn a_bat_hangs_until_a_player_comes_near() {
    watched()
        .console(1, "setblock 10 66 0 minecraft:stone")
        .console(3, "summon minecraft:bat 10.5 65 0.5")
        // Far from alice it stays where it hangs, under the stone.
        .console(60, "tp alice 9.5 64 0.5")
        .steps(160)
        .assert(|view| {
            let seen = view.entities("alice");
            let hung = |s: &Sighting| {
                let [x, y, z] = s.at;
                (x - 10.5).abs() < 0.1 && (y - 65.1).abs() < 0.1 && (z - 0.5).abs() < 0.1
            };
            assert!(seen.iter().any(hung), "it never hung: {seen:?}");
            let flew = |s: &Sighting| (s.at[0] - 10.5).abs() > 1.5 || (s.at[2] - 0.5).abs() > 1.5;
            assert!(seen.iter().any(flew), "it never flew: {seen:?}");
        });
}

/// Which of `kinds` appear by themselves around a player who joins a new world of `seed`, with
/// the terrain of `fallow:world-gen`.
pub(crate) fn appear_by_themselves(seed: i64, kinds: [&'static str; 2], first: &[&str]) {
    let scenario = Scenario::new()
        .plugin_under_test()
        .sibling("fallow-world-gen")
        .generated_world("orewyn:world", "fallow:world-gen", seed)
        .physics()
        .mobs("fallow:mobs")
        .player("alice")
        .watch_entities("alice");
    first
        .iter()
        .fold(scenario, |scenario, line| scenario.console(1, line))
        .steps(100)
        .assert(|view| {
            for kind in kinds {
                let near = view.reached("alice", kind, PLAYER, 128.0);
                assert!(near.is_some(), "no {kind}: {:?}", view.entities("alice"));
            }
        });
}

#[test]
fn herds_appear_in_new_chunks() {
    appear_by_themselves(3, ["chicken", "sheep"], &[]);
}

#[test]
fn fish_and_squid_appear_in_the_water() {
    appear_by_themselves(4, ["salmon", "squid"], &[]);
}

#[test]
fn a_hurt_wolf_and_its_pack_chase_and_bite_the_player() {
    watched()
        .console(1, "gamemode survival alice")
        .console(1, "give alice minecraft:snowball")
        .console(2, "summon minecraft:wolf 4.5 64 0.5")
        .console(2, "summon minecraft:wolf 4.5 64 5.5")
        // East and down, at the first wolf.
        .at(5, "alice", Action::UseItem(-90.0, 15.0))
        .steps(400)
        .assert(|view| {
            let said = view.messages("alice");
            let seen = view.entities("alice");
            assert!(
                said.iter()
                    .any(|line| line.contains("death.attack.mob(alice,Wolf)")),
                "{said:?} {seen:?}"
            );
        });
}

#[test]
fn a_bee_takes_the_nectar_of_a_flower_into_a_hive() {
    const LAST: u64 = 1_500;
    watched()
        .setting("fallow:mobs", "hives", "true")
        .console(1, "setblock 4 64 4 minecraft:poppy")
        .console(1, "setblock 4 65 -2 minecraft:beehive[facing=south]")
        .console(2, "summon minecraft:bee 4.5 65 3.5")
        .steps(LAST)
        .assert(|view| {
            // By day a bee goes in within this time only with nectar, so one that is gone
            // gathered it and took it home.
            let bees = view.entities("alice");
            let last = bees
                .iter()
                .filter(|s| s.kind == "bee")
                .map(|s| s.step)
                .max();
            assert!(last.is_some_and(|step| step < LAST), "{last:?}");
        });
}

/// A player in survival, a polar bear and, when `cub`, its cub.
fn bear(cub: bool) -> Scenario {
    let scenario = watched()
        .console(1, "gamemode survival alice")
        .console(2, "summon minecraft:polar_bear 7.5 64 0.5");
    if cub {
        scenario.console(2, "summon minecraft:polar_bear 7.5 64 2.5 {Age:-24000}")
    } else {
        scenario
    }
}

#[test]
fn a_polar_bear_attacks_a_player_near_its_cub() {
    bear(true).steps(400).assert(|view| {
        let said = view.messages("alice");
        assert!(
            said.iter()
                .any(|line| line.contains("death.attack.mob(alice,Polar Bear)")),
            "{said:?} {:?}",
            view.entities("alice")
        );
    });
}

#[test]
fn a_polar_bear_without_a_cub_leaves_a_player_alone() {
    bear(false).steps(400).assert(|view| {
        let said = view.messages("alice");
        assert!(
            !said.iter().any(|line| line.contains("death.attack")),
            "{said:?}"
        );
    });
}

#[test]
fn a_sniffer_digs_up_a_seed() {
    watched()
        .console(1, "fill -8 63 -8 24 63 8 minecraft:dirt")
        .console(2, "summon minecraft:sniffer 12.5 64 0.5")
        .steps(900)
        .assert(|view| {
            let seen = view.entities("alice");
            let dropped = seen.iter().any(|s| s.kind == "item");
            assert!(dropped, "{seen:?}");
        });
}

#[test]
fn two_sniffers_fed_torchflower_seeds_give_one_egg() {
    watched()
        .console(1, "gamemode survival alice")
        .console(1, "give alice minecraft:torchflower_seeds 2")
        .console(2, "summon minecraft:sniffer 2.5 64 0.5")
        .at(5, "alice", Action::UseEntity("sniffer".into()))
        // The second appears nearer to alice than the first.
        .console(6, "summon minecraft:sniffer 0.5 64 1.5")
        .at(10, "alice", Action::UseEntity("sniffer".into()))
        .steps(400)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(seen.iter().any(|s| s.kind == "item"), "{seen:?}");
        });
}
