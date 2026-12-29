//! The tags of the tables hold what the data packs merged into them.

#![allow(clippy::unwrap_used, reason = "a test fails loudly")]

use fallow_crafting::{Furnace, Smelting, Smithing};
use orewyn::items::Item;

fn members(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

#[test]
fn a_furnace_cooks_what_a_pack_adds_to_a_tag() {
    let mut table = Smelting::default();
    let recipe = br##"{"type": "minecraft:smelting", "ingredient": "#minecraft:logs_that_burn",
        "result": {"id": "minecraft:charcoal"}}"##;
    table.add(recipe).unwrap();
    table.set_tag("#minecraft:logs_that_burn", members(&["pack:log"]));
    assert!(table.cook(Furnace::Furnace, "pack:log").is_some());
}

#[test]
fn a_smithing_table_takes_what_a_pack_adds_to_a_tag() {
    let mut table = Smithing::default();
    let recipe = br##"{"type": "minecraft:smithing_transform",
        "template": "minecraft:netherite_upgrade_smithing_template",
        "base": "minecraft:diamond_sword", "addition": "#minecraft:netherite_tool_materials",
        "result": {"id": "minecraft:netherite_sword"}}"##;
    table.add("netherite_sword", recipe).unwrap();
    table.set_tag(
        "#minecraft:netherite_tool_materials",
        members(&["pack:ingot"]),
    );
    table
        .add_components(
            br#"{"minecraft:data_component_type": {"entries": {"minecraft:damage": {}}}}"#,
        )
        .unwrap();
    let items = [
        "minecraft:netherite_upgrade_smithing_template",
        "minecraft:diamond_sword",
        "pack:ingot",
    ];
    assert!(table.smith(&items.map(|id| Some(Item::new(id)))).is_some());
}
