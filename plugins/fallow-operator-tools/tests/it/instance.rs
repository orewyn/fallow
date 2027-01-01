//! What players see: an operator changes blocks with the debug stick and a click on a light,
//! and nobody else does, also not with the rules of Orewyn, which the plugin cancels.

use orewyn::test::prelude::*;

pub(crate) const STAIRS: (i32, i32, i32) = (2, 64, 0);
pub(crate) const LIGHT: (i32, i32, i32) = (0, 64, 2);
const DONE: u64 = 200;

pub(crate) fn right_click((x, y, z): (i32, i32, i32)) -> Action {
    Action::Use(x, y, z, Face::Up)
}

pub(crate) fn left_click((x, y, z): (i32, i32, i32)) -> Action {
    Action::StartDig(x, y, z)
}

pub(crate) fn placed(name: &str) -> Scenario {
    let (x, y, z) = STAIRS;
    let (lx, ly, lz) = LIGHT;
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player(name)
        .console(1, format!("gamemode creative {name}").as_str())
        .console(2, "setblock 2 64 0 minecraft:oak_stairs")
        .console(2, "setblock 0 64 2 minecraft:light")
        .console(3, format!("give {name} minecraft:debug_stick").as_str())
        .observe_block(DONE - 1, name, x, y, z)
        .observe_block(DONE - 1, name, lx, ly, lz)
        .steps(DONE)
}

fn said<'a>(view: &'a View, player: &str) -> Vec<&'a str> {
    let log = view.log().of_kind("action-bar");
    log.iter()
        .filter(|o| o.subject == player)
        .map(|o| o.value.as_str())
        .collect()
}

#[test]
fn an_operator_selects_and_cycles_and_raises_a_light() {
    placed("ann")
        .operator("ann", 4)
        // Without a choice, a right click changes the first property.
        .at(20, "ann", right_click(STAIRS))
        .at(40, "ann", left_click(STAIRS))
        .at(60, "ann", left_click(STAIRS))
        .at(80, "ann", right_click(STAIRS))
        .console(100, "clear ann")
        .console(101, "give ann minecraft:light")
        .at(120, "ann", right_click(LIGHT))
        .at(140, "ann", right_click(LIGHT))
        .assert(|view| {
            let blocks = view.blocks("ann").join(" ");
            assert!(blocks.contains("facing=south"), "{blocks}");
            assert!(blocks.contains("half=top"), "{blocks}");
            assert!(blocks.contains("light[level=1,"), "{blocks}");
            let said = said(view, "ann").join(" ");
            for what in ["update", "select", "facing", "half", "top"] {
                assert!(said.contains(what), "{what}: {said}");
            }
        });
}

#[test]
fn a_player_who_is_no_operator_changes_nothing() {
    placed("bob")
        .at(20, "bob", right_click(STAIRS))
        .at(40, "bob", left_click(STAIRS))
        .at(60, "bob", right_click(STAIRS))
        .console(80, "clear bob")
        .console(81, "give bob minecraft:light")
        .at(100, "bob", right_click(LIGHT))
        .assert(|view| {
            let blocks = view.blocks("bob").join(" ");
            assert!(blocks.contains("facing=north"), "{blocks}");
            assert!(blocks.contains("half=bottom"), "{blocks}");
            assert!(blocks.contains("light[level=15,"), "{blocks}");
            assert!(said(view, "bob").is_empty());
        });
}

#[test]
fn a_lever_is_used_before_the_stick_changes_it() {
    placed("ann")
        .operator("ann", 4)
        .console(3, "setblock 2 64 0 minecraft:lever[face=floor]")
        .at(20, "ann", right_click(STAIRS))
        .assert(|view| {
            let blocks = view.blocks("ann").join(" ");
            assert!(
                blocks.contains("lever[face=floor,facing=north,powered=true]"),
                "{blocks}"
            );
        });
}
