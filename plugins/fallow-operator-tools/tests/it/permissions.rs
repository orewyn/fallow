//! What players see with a permission plugin: a permission lets a player who is no operator use
//! the stick and the light, and a denial stops an operator.

use orewyn::test::prelude::*;

use crate::instance::{LIGHT, STAIRS, left_click, placed, right_click};

/// Uses the stick and then the light, after `/permit` set `names` for the player.
fn used(player: &str, names: &str) -> Scenario {
    placed(player)
        .sibling("fallow-example-permissions")
        .console(4, format!("permit {player} {names}").as_str())
        .at(20, player, left_click(STAIRS))
        .at(40, player, right_click(STAIRS))
        .console(60, format!("clear {player}").as_str())
        .console(61, format!("give {player} minecraft:light").as_str())
        .at(80, player, right_click(LIGHT))
}

#[test]
fn a_permitted_player_who_is_no_operator_uses_both() {
    used("bob", "fallow:operator-tools.*").assert(|view| {
        let blocks = view.blocks("bob").join(" ");
        assert!(blocks.contains("facing=south"), "{blocks}");
        assert!(blocks.contains("light[level=0,"), "{blocks}");
    });
}

#[test]
fn an_operator_who_is_denied_uses_neither() {
    used("ann", "-fallow:operator-tools.*")
        .operator("ann", 4)
        .assert(|view| {
            let blocks = view.blocks("ann").join(" ");
            assert!(blocks.contains("facing=north"), "{blocks}");
            assert!(blocks.contains("light[level=15,"), "{blocks}");
        });
}
