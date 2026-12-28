//! What a player sees of `/loot`.

use crate::item::{assert_said, run};

#[test]
fn tables_and_blocks_give_their_loot_to_players_and_containers() {
    run(
        &[
            "loot give alice loot minecraft:blocks/dirt",
            "clear alice dirt 0",
            "setblock 3 101 3 stone",
            "setblock 5 101 3 chest",
            "loot give alice mine 3 101 3",
            "loot insert 5 101 3 mine 3 101 3 \
             minecraft:diamond_pickaxe[enchantments={\"minecraft:silk_touch\":1}]",
            "loot replace entity alice hotbar.8 mine 3 101 3",
            "clear alice cobblestone 0",
            "item replace entity alice hotbar.7 from block 5 101 3 container.0",
            "clear alice stone 0",
            "loot spawn 7 102 7 loot minecraft:blocks/dirt",
        ],
        &[],
        |alice, _| {
            assert_said(
                alice,
                &[
                    "Dropped 1 [",
                    "Found 1 matching item(s) on player alice",
                    " from loot table minecraft:blocks/stone",
                    "Found 2 matching item(s) on player alice",
                    "Replaced 1 slot(s) on alice",
                ],
            );
        },
    );
}

#[test]
fn mobs_drop_what_their_data_says_and_a_line_catches_from_its_table() {
    run(
        &[
            "summon sheep 3 101 3 {Color:14b,NoAI:1b}",
            "loot give alice kill @e[type=sheep,limit=1]",
            "clear alice red_wool 0",
            "summon cow 5 101 5 {NoAI:1b}",
            "loot give alice kill @e[type=cow,limit=1]",
            "loot give alice kill alice",
            "loot give alice fish minecraft:gameplay/fishing/fish 3 100 3",
        ],
        &[],
        |alice, _| {
            assert_said(
                alice,
                &[
                    " from loot table minecraft:entities/sheep",
                    "Found 1 matching item(s) on player alice",
                    " from loot table minecraft:entities/cow",
                    "Dropped 0 items from loot table minecraft:entities/player",
                    "Dropped 1 [",
                ],
            );
        },
    );
}

#[test]
fn what_cannot_be_rolled_or_filled_says_why() {
    run(
        &[
            "setblock 5 101 3 chest",
            "loot give alice mine 3 105 3",
            "loot give alice loot minecraft:nope",
            "loot insert 3 105 3 loot minecraft:blocks/dirt",
            "loot replace block 5 101 3 container.40 loot minecraft:blocks/dirt",
            "loot give alice mine 5 101 3 mainhand",
            "summon arrow 3 105 3 {NoGravity:1b}",
            "loot give alice kill @e[type=arrow,limit=1]",
        ],
        &[],
        |alice, _| {
            assert_said(
                alice,
                &[
                    "Block minecraft:air has no loot table",
                    "Can't find element 'minecraft:nope' in registry 'minecraft:loot_table'",
                    "Target position 3, 105, 3 is not a container",
                    "The target does not have slot container.40",
                    "Entity minecraft:arrow has no loot table",
                ],
            );
        },
    );
}
