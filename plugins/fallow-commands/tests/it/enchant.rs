//! What a player sees of `/enchant`.

use crate::commands::assert_said;
use crate::item::run;

#[test]
fn a_held_item_takes_the_enchantment_and_keeps_its_others() {
    run(
        &[
            "item replace entity alice weapon.mainhand with diamond_sword",
            "enchant alice sharpness 5",
            "enchant alice unbreaking",
            "enchant alice sharpness",
        ],
        &[],
        |alice, _| {
            assert_said(
                alice,
                &[
                    "Applied enchantment ",
                    "enchantment.minecraft.sharpness",
                    "enchantment.level.5",
                    "enchantment.minecraft.unbreaking",
                    " to alice's item",
                    "minecraft:diamond_sword cannot support that enchantment",
                ],
            );
        },
    );
}

#[test]
fn enchant_refuses_what_vanilla_refuses() {
    run(
        &[
            "enchant alice sharpness",
            "item replace entity alice weapon.mainhand with diamond_sword",
            "enchant alice sharpness 6",
            "enchant alice efficiency",
            "enchant alice sharpness",
            "enchant alice smite",
            "enchant @a mending",
        ],
        &[],
        |alice, bob| {
            assert_said(
                alice,
                &[
                    "alice is not holding any item",
                    "6 is higher than the maximum level of 5 supported by that enchantment",
                    "minecraft:diamond_sword cannot support that enchantment",
                    " to 2 entities",
                ],
            );
            assert!(!alice.contains("enchantment.minecraft.smite"), "{alice}");
            assert!(!bob.contains("cannot support"), "{bob}");
        },
    );
}

#[test]
fn a_mob_holds_an_enchanted_item_after_the_command() {
    run(
        &[
            "summon zombie",
            "item replace entity @e[type=zombie] weapon.mainhand with bow",
            "enchant @e[type=zombie] power 3",
            "enchant @e[type=zombie] power",
        ],
        &[],
        |alice, _| {
            assert_said(
                alice,
                &[
                    "enchantment.minecraft.power",
                    " to minecraft:zombie's item",
                    "minecraft:bow cannot support that enchantment",
                ],
            );
        },
    );
}

#[test]
fn enchant_works_from_the_console() {
    run(
        &["enchant alice fortune"],
        &[
            "item replace entity alice weapon.mainhand with diamond_pickaxe",
            "enchant alice fortune 3",
        ],
        // The console's enchantment is on the pickaxe, so a second one conflicts.
        |alice, _| assert_said(alice, &["minecraft:diamond_pickaxe cannot support"]),
    );
}
