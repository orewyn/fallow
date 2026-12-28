//! What a player sees of the dolphins of a world that names `fallow:mobs`.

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

/// `alice` in water one block deep, which dolphins reach, with a stone rim around it.
fn shallows() -> Scenario {
    arena()
        .console(1, "fill -5 64 -5 9 64 5 minecraft:stone")
        .console(1, "fill -4 64 -4 8 64 4 minecraft:water")
}

/// The shallows with a dolphin, where `alice` swims, and then loses any Dolphin's Grace.
fn swimming() -> Scenario {
    shallows()
        .operator("alice", 2)
        .console(3, "summon minecraft:dolphin 4.5 64 0.5")
        .at(20, "alice", Action::Sprint(true))
        .at(
            90,
            "alice",
            Action::Command("effect clear alice minecraft:dolphins_grace".into()),
        )
        .steps(100)
}

fn had_grace(said: &[&str]) -> bool {
    said.iter().any(|m| m.starts_with("Removed effect"))
}

#[test]
fn a_player_who_swims_near_a_dolphin_gets_dolphins_grace() {
    swimming().assert(|view| {
        let said = view.messages("alice");
        assert!(had_grace(&said), "{said:?} {:?}", view.entities("alice"));
    });
}

#[test]
fn a_dolphin_that_is_turned_off_gives_nothing() {
    swimming().without("fallow:mobs/dolphin").assert(|view| {
        let said = view.messages("alice");
        assert!(!had_grace(&said), "{said:?}");
    });
}

#[test]
fn a_dolphin_leaps_out_of_the_water() {
    arena()
        .console(1, "fill 3 63 -9 21 65 9 minecraft:stone")
        .console(1, "fill 4 64 -8 20 65 8 minecraft:water")
        .console(3, "summon minecraft:dolphin 12.5 65 0.5")
        .steps(1_200)
        .assert(|view| {
            let seen = view.entities("alice");
            let above = seen.iter().any(|s| s.kind == "dolphin" && s.at[1] > 66.3);
            assert!(above, "{seen:?}");
        });
}

#[test]
fn a_hurt_dolphin_and_its_pod_bite_the_player() {
    shallows()
        .console(1, "gamemode survival alice")
        .console(1, "give alice minecraft:snowball")
        .console(2, "summon minecraft:dolphin 4.5 64 0.5")
        .console(2, "summon minecraft:dolphin 4.5 64 3.5")
        // East and down, at the first dolphin.
        .at(5, "alice", Action::UseItem(-90.0, 30.0))
        .steps(600)
        .assert(|view| {
            let said = view.messages("alice");
            let seen = view.entities("alice");
            assert!(
                said.iter()
                    .any(|line| line.contains("death.attack.mob(alice,Dolphin)")),
                "{said:?} {seen:?}"
            );
        });
}

/// The column of a `locate` answer, such as `... is at [96, ~, -40] (104 blocks away)`.
fn column(line: &str) -> Option<[f64; 2]> {
    let (x, rest) = line.split_once(" is at [")?.1.split_once(", ~, ")?;
    let z = rest.split_once(']')?.0;
    Some([x.parse().ok()?, z.parse().ok()?])
}

#[test]
fn a_dolphin_that_is_fed_leads_to_a_shipwreck_or_a_ruin() {
    // A pool high above the terrain, wide enough to show which way the dolphin swims.
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .sibling("fallow-world-gen")
        .generated_world("orewyn:world", "fallow:world-gen", 5)
        .physics()
        .mobs("fallow:mobs")
        .player("alice")
        .watch_entities("alice")
        .operator("alice", 2)
        .console(1, "gamemode creative alice")
        .console(40, "fill -21 199 -21 21 201 21 minecraft:stone")
        .console(41, "fill -20 200 -20 20 201 20 minecraft:water")
        .console(42, "tp alice 0.5 202 0.5")
        .console(60, "give alice minecraft:cod")
        .console(60, "summon minecraft:dolphin 1.5 200 0.5")
        .at(80, "alice", Action::UseEntity("dolphin".into()));
    let treasure = [
        "shipwreck",
        "shipwreck_beached",
        "ocean_ruin_cold",
        "ocean_ruin_warm",
    ];
    for (step, structure) in (90..).zip(treasure) {
        let command = format!("locate structure minecraft:{structure}");
        scenario = scenario.at(step, "alice", Action::Command(command));
    }
    scenario.steps(600).assert(|view| {
        let said = view.messages("alice");
        let far = |[x, z]: [f64; 2]| (x - 1.5).hypot(z - 0.5);
        let found = said.iter().filter_map(|line| column(line));
        let nearest = found.min_by(|&a, &b| far(a).total_cmp(&far(b)));
        let nearest = nearest.expect("a structure is found");
        let [dx, dz] = [nearest[0] - 1.5, nearest[1] - 0.5];
        let seen = view.entities("alice");
        // How far it came towards the nearest.
        let came = |s: &Sighting| {
            let [x, _, z] = s.at;
            ((x - 1.5) * dx + (z - 0.5) * dz) / far(nearest)
        };
        let led = seen.iter().any(|s| s.kind == "dolphin" && came(s) > 8.0);
        assert!(led, "{said:?} {seen:?}");
    });
}
