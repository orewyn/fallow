//! The commands follow the tags of the world's data packs.

use crate::commands::{alice, assert_said, said, typed};

#[test]
fn fillbiome_replaces_what_a_pack_adds_to_a_biome_tag() {
    let pack = alice().data_pack(
        "data/minecraft/tags/worldgen/biome/is_ocean.json",
        r#"{"values":["minecraft:desert"]}"#,
    );
    let lines = [
        "fillbiome 0 100 0 1 101 1 desert",
        "fillbiome 0 100 0 1 101 1 taiga replace #minecraft:is_ocean",
    ];
    typed(pack, 10, &lines).steps(40).assert(|view| {
        let said = said(view, "alice");
        assert!(!said.contains("No biome entries were changed"), "{said}");
        assert_eq!(
            said.matches("8 biome entry/entries set").count(),
            2,
            "{said}"
        );
    });
}

#[test]
fn enchant_refuses_what_a_pack_adds_to_an_exclusive_set() {
    let pack = alice().data_pack(
        "data/minecraft/tags/enchantment/exclusive_set/damage.json",
        r#"{"values":["minecraft:unbreaking"]}"#,
    );
    let lines = [
        "item replace entity alice weapon.mainhand with diamond_sword",
        "enchant alice unbreaking",
        "enchant alice sharpness",
    ];
    typed(pack, 10, &lines).steps(50).assert(|view| {
        let said = said(view, "alice");
        assert_said(
            &said,
            &["minecraft:diamond_sword cannot support that enchantment"],
        );
        assert!(!said.contains("enchantment.minecraft.sharpness"), "{said}");
    });
}
