//! What a player sees of `/data`.

use crate::commands::assert_said;
use crate::item::run;

#[test]
fn a_storage_is_merged_changed_read_and_cleared() {
    run(
        &[
            "data merge storage s {list:[2],name:\"abcdef\"}",
            "data merge storage s {name:\"abcdef\"}",
            "data modify storage s list append value 3",
            "data modify storage s list prepend value 0",
            "data modify storage s list insert 1 value 1",
            "data get storage s list",
            "data get storage s list[-1] 2.5",
            "data modify storage s cut set string storage s name 1 -2",
            "data get storage s cut",
            "data modify storage s list append from storage s list[0]",
            "data get storage s list",
            "data modify storage s name append value 1",
            "data remove storage s cut",
            "data get storage s cut",
            "data get storage s",
        ],
        &[],
        |alice, _| {
            assert_said(
                alice,
                &[
                    "Modified storage minecraft:s",
                    "Nothing changed. The specified properties already have these values",
                    "Storage minecraft:s has the following contents: ",
                    "[[gold]0, [gold]1, [gold]2, [gold]3]",
                    "list[-1] in storage minecraft:s after scale factor of 2.50 is 7",
                    r#"contents: \"[green]bcd\""#,
                    "[[gold]0, [gold]1, [gold]2, [gold]3, [gold]0]",
                    "Expected a list: got ",
                    "Found no elements matching cut",
                ],
            );
        },
    );
}

#[test]
fn a_block_entity_is_read_and_changed() {
    run(
        &[
            "setblock 3 101 3 chest",
            "data get block 3 101 3 id",
            "data merge block 3 101 3 {Items:[{Slot:0b,id:\"minecraft:stone\",count:3}]}",
            "data get block 3 101 3 Items[0].count",
            "data modify block 3 101 3 Items[0].count set value 5",
            "data get block 3 101 3 Items[0].count 2",
            "data remove block 3 101 3 Items[0]",
            "data get block 3 101 3 Items",
            "data get block 3 100 3",
        ],
        &[],
        |alice, _| {
            assert_said(
                alice,
                &[
                    r#"block data: \"[green]minecraft:chest\""#,
                    "Modified block data of 3, 101, 3",
                    "3, 101, 3 has the following block data: ",
                    "Items[0].count on block 3, 101, 3 after scale factor of 2.00 is 10",
                    "The target block is not a block entity",
                ],
            );
        },
    );
}

#[test]
fn a_mob_is_changed_and_a_player_is_only_read() {
    run(
        &[
            "summon pig",
            "data merge entity @e[type=pig,limit=1] {Health:5f}",
            "data get entity @e[type=pig,limit=1] Health",
            "data get entity bob Health",
            "data merge entity bob {Health:5f}",
        ],
        &[],
        |alice, _| {
            assert_said(
                alice,
                &[
                    "Modified entity data of minecraft:pig",
                    "minecraft:pig has the following entity data: ",
                    "bob has the following entity data: ",
                    "Unable to modify player data",
                ],
            );
        },
    );
}
