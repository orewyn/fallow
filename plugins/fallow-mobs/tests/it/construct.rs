//! What a player sees of the golems that a player or a dispenser builds.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// An arena where `alice` holds a stack of `head`.
fn holding(head: &str) -> Scenario {
    watched()
        // A random tick would weather a copper chest.
        .console(1, "gamerule random_tick_speed 0")
        .console(1, "gamerule spawn_mobs false")
        .console(1, &format!("give alice minecraft:{head} 4"))
}

fn fill(scenario: Scenario, blocks: &[([i32; 3], &str)]) -> Scenario {
    blocks.iter().fold(scenario, |s, ([x, y, z], block)| {
        s.console(2, &format!("setblock {x} {y} {z} {block}"))
    })
}

/// Has `alice` told `word` at step 50 when `condition` of `execute` holds.
fn told(scenario: Scenario, condition: &str, word: &str) -> Scenario {
    let line = format!("execute {condition} run tellraw alice \"{word}\"");
    scenario.console(50, &line)
}

fn heard(view: &View, word: &str) -> bool {
    view.messages("alice").iter().any(|l| l.contains(word))
}

/// Has `alice` read `key` of the golem at step 40. Only `/data` of fallow reads it.
fn read(scenario: Scenario, golem: &str, key: &str) -> Scenario {
    let line = format!("data get entity @e[type={golem},limit=1] {key}");
    scenario
        .sibling("fallow-commands")
        .operator("alice", 2)
        .at(40, "alice", Action::Command(line))
}

/// `alice` sets her head on the block at `on`.
fn place(scenario: Scenario, [x, y, z]: [i32; 3]) -> Scenario {
    scenario.at(10, "alice", Action::Use(x, y, z, Face::Up))
}

/// A dispenser at (3, y, 0) that faces (2, y, 0) gets power with one carved pumpkin.
fn dispense(scenario: Scenario, y: i32) -> Scenario {
    let dispenser =
        "dispenser[facing=west]{Items:[{Slot:0b,id:\"minecraft:carved_pumpkin\",count:1}]}";
    scenario
        .console(3, &format!("setblock 3 {y} 0 {dispenser}"))
        .console(10, &format!("setblock 4 {y} 0 minecraft:redstone_block"))
}

// The floor is at y = 63, and an iron golem wants air beside its foot.
const SNOW: [([i32; 3], &str); 2] = [([2, 64, 0], "snow_block"), ([2, 65, 0], "snow_block")];
const IRON: [([i32; 3], &str); 4] = [
    ([2, 64, 0], "iron_block"),
    ([2, 65, -1], "iron_block"),
    ([2, 65, 0], "iron_block"),
    ([2, 65, 1], "iron_block"),
];

/// Observes the blocks and asks for the golem, and expects every block to be air.
fn gone(scenario: Scenario, golem: &str, blocks: &[([i32; 3], &str)]) {
    let scenario = blocks.iter().fold(scenario, |s, ([x, y, z], _)| {
        s.observe_block(49, "alice", *x, *y, *z)
    });
    told(scenario, &format!("if entity @e[type={golem}]"), "built")
        .steps(55)
        .assert(|view| {
            assert!(heard(view, "built"), "{:?}", view.messages("alice"));
            let left = view.blocks("alice");
            assert!(
                left.iter().all(|b| b.ends_with("minecraft:air")),
                "{left:?}"
            );
        });
}

#[test]
fn a_player_builds_a_snow_golem_of_a_pumpkin_and_two_blocks_of_snow() {
    gone(
        place(fill(holding("carved_pumpkin"), &SNOW), [2, 65, 0]),
        "snow_golem",
        &SNOW,
    );
}

#[test]
fn a_dispenser_builds_a_snow_golem() {
    gone(
        dispense(fill(holding("carved_pumpkin"), &SNOW), 66),
        "snow_golem",
        &SNOW,
    );
}

#[test]
fn a_player_builds_an_iron_golem_that_keeps_their_side() {
    // Orewyn has no advancements of its own.
    let built =
        place(fill(holding("jack_o_lantern"), &IRON), [2, 65, 0]).sibling("fallow-advancements");
    read(built, "iron_golem", "PlayerCreated")
        .steps(55)
        .assert(|view| {
            let said = view.messages("alice");
            assert!(heard(view, "entity data: [gold]1[red]b"), "{said:?}");
            assert!(heard(view, "summon_iron_golem"), "{said:?}");
        });
}

#[test]
fn a_dispenser_builds_an_iron_golem() {
    gone(
        dispense(fill(holding("carved_pumpkin"), &IRON), 66),
        "iron_golem",
        &IRON,
    );
}

#[test]
fn an_iron_golem_is_found_lying_flat() {
    // The head goes to (2, 64, 0), its body west of it on the floor of the air.
    let flat = [
        ([1, 64, 0], "iron_block"),
        ([1, 64, -1], "iron_block"),
        ([1, 64, 1], "iron_block"),
        ([0, 64, 0], "iron_block"),
        ([2, 63, 0], "stone"),
    ];
    let scenario = place(fill(holding("carved_pumpkin"), &flat), [2, 63, 0]).at(
        1,
        "alice",
        Action::MoveTo(0.5, 64.0, 3.5),
    );
    told(scenario, "if entity @e[type=iron_golem]", "built")
        .steps(55)
        .assert(|view| assert!(heard(view, "built"), "{:?}", view.messages("alice")));
}

/// A copper golem of `copper` that `alice` builds, and what stands where the copper did.
fn copper(copper: &'static str, beside: Option<&str>) -> Scenario {
    let mut blocks = vec![([2, 64, 0], copper)];
    if let Some(chest) = beside {
        blocks.push(([3, 64, 0], chest));
    }
    place(fill(holding("carved_pumpkin"), &blocks), [2, 64, 0])
        .observe_block(49, "alice", 2, 64, 0)
        .observe_block(49, "alice", 3, 64, 0)
}

#[test]
fn a_copper_golem_has_the_weathering_of_its_block_and_leaves_its_chest() {
    let built = copper("waxed_weathered_copper", None);
    read(built, "copper_golem", "weather_state")
        .steps(55)
        .assert(|view| {
            assert!(heard(view, "weathered"), "{:?}", view.messages("alice"));
            let chest = &view.blocks("alice")[0];
            let want = "waxed_weathered_copper_chest[facing=north,type=single,waterlogged=false]";
            assert!(chest.ends_with(want), "{chest}");
        });
}

#[test]
fn a_dispenser_builds_a_copper_golem() {
    let blocks = [([2, 64, 0], "oxidized_copper")];
    let built =
        dispense(fill(holding("carved_pumpkin"), &blocks), 65).observe_block(49, "alice", 2, 64, 0);
    told(built, "if entity @e[type=copper_golem]", "built")
        .steps(55)
        .assert(|view| {
            assert!(heard(view, "built"), "{:?}", view.messages("alice"));
            let chest = &view.blocks("alice")[0];
            assert!(chest.contains("oxidized_copper_chest["), "{chest}");
        });
}

#[test]
fn the_chest_joins_one_beside_it_as_the_less_weathered_of_the_two() {
    let beside =
        "oxidized_copper_chest[facing=north]{Items:[{Slot:0b,id:\"minecraft:diamond\",count:3}]}";
    // A comparator lights the lamp while the chests hold something.
    copper("exposed_copper", Some(beside))
        .console(3, "setblock 4 64 0 minecraft:comparator[facing=west]")
        .console(3, "setblock 5 64 0 minecraft:redstone_lamp")
        .observe_block(49, "alice", 5, 64, 0)
        .steps(55)
        .assert(|view| {
            let blocks = view.blocks("alice");
            let mine = "exposed_copper_chest[facing=north,type=left,waterlogged=false]";
            let theirs = "exposed_copper_chest[facing=north,type=right,waterlogged=false]";
            assert!(blocks[0].ends_with(mine), "{blocks:?}");
            assert!(blocks[1].ends_with(theirs), "{blocks:?}");
            assert!(blocks[2].contains("lit=true"), "{blocks:?}");
        });
}

#[test]
fn a_player_builds_nothing_out_of_blocks_that_they_may_not_change() {
    // The border ends before the arm at x = 3.
    let arms = [
        ([2, 64, 0], "iron_block"),
        ([1, 65, 0], "iron_block"),
        ([2, 65, 0], "iron_block"),
        ([3, 65, 0], "iron_block"),
    ];
    let scenario = fill(holding("carved_pumpkin"), &arms).console(5, "worldborder set 6");
    let scenario = place(scenario, [2, 65, 0]).observe_block(49, "alice", 2, 65, 0);
    told(scenario, "unless entity @e[type=iron_golem]", "no golem")
        .steps(55)
        .assert(|view| {
            assert!(heard(view, "no golem"), "{:?}", view.messages("alice"));
            let block = &view.blocks("alice")[0];
            assert!(block.ends_with("iron_block"), "{block}");
        });
}

#[test]
fn a_golem_that_is_built_counts_for_an_advancement_of_a_data_pack() {
    let pack = holding("carved_pumpkin").data_pack(
        "data/test/advancement/golem.json",
        r#"{"criteria":{"built":{"trigger":"minecraft:summoned_entity","conditions":{"entity":{
            "type":"minecraft:entity_properties","entity":"this",
            "predicate":{"minecraft:entity_type":"minecraft:snow_golem"}}}}},
            "display":{"icon":{"id":"minecraft:carved_pumpkin"},"title":"a_built_golem",
            "description":""}}"#,
    );
    place(fill(pack, &SNOW), [2, 65, 0])
        .steps(55)
        .assert(|view| {
            let said = view.messages("alice");
            assert!(heard(view, "a_built_golem"), "{said:?}");
        });
}
