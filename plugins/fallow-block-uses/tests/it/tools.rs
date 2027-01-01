//! What players see of an axe, a hoe and a shovel on blocks.

use orewyn::test::prelude::*;

const DONE: u64 = 60;
/// The blocks in reach of the player, by their x.
const AT: i32 = 1;

/// A survival player who holds `tool`, beside `block` on the floor.
fn holding(tool: &str, block: &str) -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("ann")
        .operator("ann", 4)
        .console(1, "gamemode survival ann")
        .console(1, "tp ann 0.5 64 0.5")
        .console(2, &format!("setblock {AT} 64 0 {block}"))
        .console(3, &format!("give ann {tool}"))
        .observe_block(DONE - 1, "ann", AT, 64, 0)
        .steps(DONE)
}

fn click(scenario: Scenario, face: Face) -> Scenario {
    scenario.at(20, "ann", Action::Use(AT, 64, 0, face))
}

/// Asks, with a count of 0, how many of `item` the player holds.
fn asks(scenario: Scenario, item: &str) -> Scenario {
    scenario.at(40, "ann", Action::Command(format!("clear @s {item} 0")))
}

fn leaves(scenario: Scenario, block: &str) {
    scenario.assert(|view| {
        let seen = view.blocks("ann").join(" ");
        assert!(seen.contains(&format!(" minecraft:{block}")), "{seen}");
    });
}

/// `tool` turns `before` into `after` and wears by one.
fn turns(tool: &str, before: &str, after: &str) {
    let scenario = click(holding(tool, before), Face::Up);
    asks(scenario, &format!("{tool}[damage=1]")).assert(|view| {
        let seen = view.blocks("ann").join(" ");
        assert!(seen.contains(&format!(" minecraft:{after}")), "{seen}");
        let said = view.messages("ann").join(" ");
        assert!(said.contains("Found 1 matching item"), "{said}");
    });
}

#[test]
fn an_axe_strips_wood_and_keeps_its_axis() {
    turns("iron_axe", "oak_log[axis=x]", "stripped_oak_log[axis=x]");
    turns("stone_axe", "crimson_hyphae", "stripped_crimson_hyphae");
}

#[test]
fn a_hoe_tills_and_a_shovel_makes_a_path() {
    turns("iron_hoe", "grass_block", "farmland");
    turns("iron_hoe", "coarse_dirt", "dirt");
    turns("iron_shovel", "podzol", "dirt_path");
}

#[test]
fn a_shovel_puts_out_a_campfire() {
    turns("iron_shovel", "campfire", "campfire[facing=north,lit=false");
    turns(
        "iron_shovel",
        "soul_campfire",
        "soul_campfire[facing=north,lit=false",
    );
}

#[test]
fn a_hoe_takes_the_roots_out_of_rooted_dirt() {
    let scenario = click(holding("iron_hoe", "rooted_dirt"), Face::Up);
    asks(scenario, "hanging_roots").assert(|view| {
        let seen = view.blocks("ann").join(" ");
        assert!(seen.contains(" minecraft:dirt"), "{seen}");
        let said = view.messages("ann").join(" ");
        assert!(said.contains("Found 1 matching item"), "{said}");
    });
}

#[test]
fn a_hoe_and_a_shovel_need_air_above_and_no_click_from_below() {
    for tool in ["iron_hoe", "iron_shovel"] {
        leaves(click(holding(tool, "dirt"), Face::Down), "dirt");
        let covered = holding(tool, "dirt").console(3, &format!("setblock {AT} 65 0 stone"));
        leaves(click(covered, Face::Up), "dirt");
    }
}

#[test]
fn a_shield_in_the_other_hand_holds_an_axe_back() {
    let shielded = holding("iron_axe", "oak_log")
        // Orewyn has no `/item`: the plugin `fallow:commands` does.
        .sibling("fallow-commands")
        .console(4, "item replace entity ann weapon.offhand with shield");
    leaves(click(shielded, Face::Up), "oak_log");
}

#[test]
fn the_tags_of_a_data_pack_are_followed() {
    for (tool, tag, after) in [
        ("iron_hoe", "turns_into_farmland", "farmland"),
        ("iron_shovel", "turns_into_dirt_path", "dirt_path"),
    ] {
        let pack = holding(tool, "stone").data_pack(
            &format!("data/minecraft/tags/block/{tag}.json"),
            r#"{"values":["minecraft:stone"]}"#,
        );
        leaves(click(pack, Face::Up), after);
    }
}
