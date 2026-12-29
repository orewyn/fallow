//! What a player sees of the copper golems of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// A copper chest, a chest with a comparator and a lamp beside it, and a golem.
fn sorting() -> Scenario {
    // The golem comes from the side, so that the player is not in its way.
    watched()
        .console(1, "setblock 2 64 2 minecraft:copper_chest")
        .console(1, "setblock 2 64 -3 minecraft:chest{Items:[]}")
        .console(1, "setblock 3 64 -3 minecraft:comparator[facing=west]")
        .console(1, "setblock 4 64 -3 minecraft:redstone_lamp")
        // The same beside the copper chest.
        .console(1, "setblock 3 64 2 minecraft:comparator[facing=west]")
        .console(1, "setblock 4 64 2 minecraft:redstone_lamp")
        .console(2, "give alice minecraft:diamond 20")
        // Into the first slot of the copper chest.
        .at(5, "alice", Action::Use(2, 64, 2, Face::Up))
        .at(8, "alice", Action::ClickMenu(54))
        .at(10, "alice", Action::ClickMenu(0))
        .at(12, "alice", Action::CloseMenu)
        .console(15, "summon minecraft:copper_golem 4.5 64 0.5")
}

#[test]
fn a_golem_carries_from_a_copper_chest_to_a_chest_and_comes_back() {
    sorting()
        .observe_block(14, "alice", 4, 64, 2)
        .observe_block(14, "alice", 4, 64, -3)
        .observe_block(1500, "alice", 4, 64, 2)
        .observe_block(1500, "alice", 4, 64, -3)
        // It carries 16 at most, so the copper chest is empty only after it came back. At each
        // step the lamp of the chest at -3 comes first.
        .steps(1500)
        .assert(|view| {
            let lamps = view.blocks("alice");
            let lit: Vec<bool> = lamps.iter().map(|b| b.contains("lit=true")).collect();
            assert_eq!(lit, [false, true, true, false], "{lamps:?}");
        });
}

#[test]
fn a_golem_that_is_turned_off_carries_nothing() {
    sorting()
        .without("fallow:mobs/copper_golem")
        .observe_block(600, "alice", 4, 64, -3)
        .steps(600)
        .assert(|view| {
            let lamp = view.blocks("alice");
            assert!(lamp.iter().all(|b| !b.contains("lit=true")), "{lamp:?}");
        });
}

#[test]
fn honeycomb_on_a_golem_is_used_up() {
    watched()
        .operator("alice", 2)
        .console(1, "gamemode survival alice")
        .console(1, "give alice minecraft:honeycomb 2")
        .console(2, "summon minecraft:copper_golem 2.5 64 0.5")
        .at(20, "alice", Action::UseEntity("copper_golem".into()))
        // A waxed golem takes no more.
        .at(40, "alice", Action::UseEntity("copper_golem".into()))
        .at(
            60,
            "alice",
            Action::Command("clear alice minecraft:honeycomb 0".into()),
        )
        .steps(70)
        .assert(|view| {
            let said = view.messages("alice");
            assert!(
                said.iter()
                    .any(|line| line.contains("Found 1 matching item(s) on player alice")),
                "{said:?}"
            );
        });
}
//! What a player sees of the golems of a world that names `fallow:mobs`.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// The arena with `alice` in survival, at night, where no mob spawns by itself.
fn field() -> Scenario {
    watched()
        .console(1, "gamemode survival alice")
        .console(1, "time set midnight")
        .console(1, "gamerule spawn_mobs false")
}

/// [`field`] with the commands of fallow, for `damage` and `fillbiome`.
fn commands() -> Scenario {
    field().sibling("fallow-commands")
}

/// Has `alice` told `word` at `step` when `condition` of `execute` holds.
fn told(scenario: Scenario, step: u64, condition: &str, word: &str) -> Scenario {
    let line = format!("execute {condition} run tellraw alice \"{word}\"");
    scenario.console(step, &line)
}

fn heard(view: &View, word: &str) -> bool {
    view.messages("alice").iter().any(|l| l.contains(word))
}

fn saw(view: &View) -> String {
    format!(
        "{:?} {:?}",
        view.messages("alice"),
        view.entities("alice").last()
    )
}

#[test]
fn an_iron_golem_flings_a_monster_and_kills_it() {
    let zombie = field()
        .console(2, "summon minecraft:iron_golem 4.5 64 4.5")
        .console(2, "summon minecraft:zombie 7.5 64 4.5");
    told(zombie, 299, "unless entity @e[type=zombie]", "gone")
        .steps(300)
        .assert(|view| {
            let flung = view
                .entities("alice")
                .iter()
                .any(|s| s.kind == "zombie" && s.at[1] > 64.3);
            assert!(flung, "never flung: {}", saw(view));
            assert!(heard(view, "gone"), "{}", saw(view));
        });
}

#[test]
fn an_iron_golem_leaves_a_creeper_alone() {
    let creeper = field()
        .console(2, "summon minecraft:iron_golem 4.5 64 4.5")
        .console(2, "summon minecraft:creeper 7.5 64 4.5 {NoAI:1b}");
    told(creeper, 199, "if entity @e[type=creeper]", "there")
        .steps(200)
        .assert(|view| assert!(heard(view, "there"), "{}", saw(view)));
}

/// An iron golem of `data` that `alice` throws a snowball at.
fn pelted(data: &str) -> Scenario {
    field()
        .console(1, "give alice minecraft:snowball")
        .console(2, &format!("summon minecraft:iron_golem 4.5 64 0.5 {data}"))
        // East and down, at the golem.
        .at(10, "alice", Action::UseItem(-90.0, 10.0))
        .steps(300)
}

#[test]
fn an_iron_golem_goes_for_a_player_who_hits_it() {
    pelted("").assert(|view| {
        let hit = view
            .messages("alice")
            .iter()
            .any(|l| l.contains("death.attack.mob(alice,Iron Golem)"));
        assert!(hit, "{}", saw(view));
    });
}

#[test]
fn an_iron_golem_that_a_player_built_never_turns_on_them() {
    pelted("{PlayerCreated:1b}").assert(|view| {
        let hit = view
            .messages("alice")
            .iter()
            .any(|l| l.contains("death.attack"));
        assert!(!hit, "{}", saw(view));
    });
}

#[test]
fn an_iron_golem_goes_for_a_player_who_hits_a_villager() {
    field()
        .console(1, "give alice minecraft:snowball")
        .console(2, "summon minecraft:iron_golem 2.5 64 6.5")
        .console(2, "summon minecraft:villager 4.5 64 0.5 {NoAI:1b}")
        // East and down, at the villager.
        .at(10, "alice", Action::UseItem(-90.0, 10.0))
        .steps(300)
        .assert(|view| {
            let said = view.messages("alice");
            let hit = said
                .iter()
                .any(|l| l.contains("death.attack.mob(alice,Iron Golem)"));
            assert!(hit, "{}", saw(view));
        });
}

/// An iron golem, hurt by `damage`, that `alice` uses one of her 2 ingots on. She has `left`
/// of them afterwards.
fn repaired(damage: u32, left: u32) {
    commands()
        .console(1, "op alice")
        .console(1, "give alice minecraft:iron_ingot 2")
        .console(
            2,
            "summon minecraft:iron_golem 2.5 64 0.5 {PlayerCreated:1b}",
        )
        .console(5, &format!("damage @e[type=iron_golem,limit=1] {damage}"))
        .at(30, "alice", Action::UseEntity("iron_golem".into()))
        // A count of 0 only counts them.
        .at(
            45,
            "alice",
            Action::Command("clear alice minecraft:iron_ingot 0".into()),
        )
        .steps(60)
        .assert(|view| {
            let found = format!("Found {left} matching item");
            assert!(heard(view, &found), "{}", saw(view));
        });
}

#[test]
fn iron_repairs_a_hurt_iron_golem() {
    repaired(40, 1);
}

#[test]
fn a_whole_iron_golem_takes_no_iron() {
    repaired(0, 2);
}

#[test]
fn a_snow_golem_throws_snowballs_at_a_monster() {
    field()
        .console(2, "summon minecraft:snow_golem 4.5 64 4.5")
        .console(2, "summon minecraft:zombie 11.5 64 4.5 {NoAI:1b}")
        .steps(100)
        .assert(|view| {
            let thrown = view.entities("alice").iter().any(|s| s.kind == "snowball");
            assert!(thrown, "{}", saw(view));
        });
}

/// A snow golem in `biome`, asked after at step 200 whether it is still there.
fn snow_golem_in(biome: &str) -> Scenario {
    let golem = commands()
        .console(1, &format!("fillbiome -8 63 -8 8 70 8 minecraft:{biome}"))
        .console(5, "summon minecraft:snow_golem 4.5 64 4.5");
    let golem = told(golem, 199, "if entity @e[type=snow_golem]", "stands");
    let golem = told(golem, 199, "unless entity @e[type=snow_golem]", "melted");
    golem.steps(200)
}

#[test]
fn a_snow_golem_melts_in_a_desert() {
    snow_golem_in("desert").assert(|view| assert!(heard(view, "melted"), "{}", saw(view)));
}

#[test]
fn a_snow_golem_leaves_snow_in_the_cold() {
    let golem = snow_golem_in("snowy_plains");
    told(golem, 199, "if block 4 64 4 minecraft:snow", "snowed").assert(|view| {
        assert!(
            heard(view, "stands") && heard(view, "snowed"),
            "{}",
            saw(view)
        );
    });
}

#[test]
fn a_snow_golem_melts_in_the_rain() {
    let golem = field()
        .console(1, "weather rain")
        .console(5, "summon minecraft:snow_golem 4.5 64 4.5");
    told(golem, 199, "unless entity @e[type=snow_golem]", "melted")
        .steps(200)
        .assert(|view| assert!(heard(view, "melted"), "{}", saw(view)));
}

#[test]
fn a_golem_that_is_turned_off_leaves_monsters_alone() {
    let zombie = field()
        .without("fallow:mobs/iron_golem")
        .console(2, "summon minecraft:iron_golem 4.5 64 4.5")
        .console(2, "summon minecraft:zombie 7.5 64 4.5 {NoAI:1b}");
    told(zombie, 199, "if entity @e[type=zombie]", "unhurt")
        .steps(200)
        .assert(|view| assert!(heard(view, "unhurt"), "{}", saw(view)));
}

#[test]
fn a_snow_golem_that_is_turned_off_stands_in_a_desert() {
    let golem = commands()
        .without("fallow:mobs/snow_golem")
        .console(1, "fillbiome -8 63 -8 8 70 8 minecraft:desert")
        .console(5, "summon minecraft:snow_golem 4.5 64 4.5");
    told(golem, 199, "if entity @e[type=snow_golem]", "stands")
        .steps(200)
        .assert(|view| assert!(heard(view, "stands"), "{}", saw(view)));
}
