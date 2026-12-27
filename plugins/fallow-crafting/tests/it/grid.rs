//! Vanilla's recipes in the player's own grid, with `vanilla:crafting` off. The harness
//! presses no stonecutter button, so no test here cuts stone.

use orewyn::test::{Action, Scenario};

use crate::data::item_id;

#[test]
fn the_grid_makes_vanilla_s_recipes_with_vanilla_crafting_off() {
    // A shaped or shapeless recipe, and dyeing, which `add_recipe` cannot express.
    let planks = format!(
        "(0, Stack {{ item: {}, count: 4,",
        item_id("minecraft:oak_planks")
    );
    let dyed = format!(
        "(0, Stack {{ item: {}, count: 1,",
        item_id("minecraft:leather_helmet")
    );
    Scenario::new()
        .plugin_under_test()
        .without("vanilla:crafting")
        .arena()
        .player("Ann")
        .console(2, "give Ann minecraft:oak_log")
        .console(3, "give Ann minecraft:leather_helmet")
        .console(4, "give Ann minecraft:red_dye")
        // Slot 36 is the first of the hotbar, and 1 to 4 are the grid.
        .at(8, "Ann", Action::ClickMenu(36))
        .at(10, "Ann", Action::ClickMenu(1))
        .at(20, "Ann", Action::ClickMenu(1))
        .at(22, "Ann", Action::ClickMenu(36))
        .at(24, "Ann", Action::ClickMenu(37))
        .at(26, "Ann", Action::ClickMenu(1))
        .at(28, "Ann", Action::ClickMenu(38))
        .at(30, "Ann", Action::ClickMenu(2))
        .steps(40)
        .assert(|view| {
            let seen = format!("{:?}", view.log().of_kind("inventory"));
            assert!(seen.contains(&planks), "{planks}: {seen}");
            assert!(seen.contains(&dyed), "{dyed}: {seen}");
        });
}
