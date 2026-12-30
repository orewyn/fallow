//! What players see: a dragon egg that is clicked or punched jumps away, and a plant that goes
//! into a pot is counted. The recorded case `pots` holds what the pots do.

use orewyn::test::prelude::*;

const BLOCK: (i32, i32, i32) = (2, 64, 0);
const DONE: u64 = 60;

/// A player beside `block`, under stone so that an egg that jumps straight up does not fall
/// back.
fn beside(mode: &str, block: &str) -> Scenario {
    let (x, y, z) = BLOCK;
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("ann")
        .console(1, &format!("gamemode {mode} ann"))
        .console(1, "tp ann 0.5 64 0.5")
        .console(2, &format!("setblock {x} {y} {z} {block}"))
        .console(2, &format!("setblock {x} {} {z} stone", y + 1))
        .observe_block(DONE - 1, "ann", x, y, z)
        .steps(DONE)
}

fn stays(scenario: Scenario, block: &str) {
    scenario.assert(|view| {
        let seen = view.blocks("ann").join(" ");
        assert!(seen.contains(block), "{seen}");
    });
}

#[test]
fn a_clicked_dragon_egg_jumps_away() {
    let (x, y, z) = BLOCK;
    let egg = beside("survival", "minecraft:dragon_egg");
    stays(egg.at(20, "ann", Action::Use(x, y, z, Face::Up)), "air");
}

#[test]
fn a_punched_dragon_egg_jumps_away() {
    let (x, y, z) = BLOCK;
    let egg = beside("survival", "minecraft:dragon_egg");
    stays(egg.at(20, "ann", Action::StartDig(x, y, z)), "air");
}

#[test]
fn a_plant_that_goes_into_a_pot_is_counted() {
    let (x, y, z) = BLOCK;
    beside("survival", "minecraft:flower_pot")
        // Orewyn has no `/scoreboard`: the plugin `fallow:commands` does.
        .sibling("fallow-commands")
        .operator("ann", 4)
        .console(
            3,
            "scoreboard objectives add pots minecraft.custom:minecraft.pot_flower",
        )
        .console(3, "give ann minecraft:poppy")
        .at(20, "ann", Action::Use(x, y, z, Face::Up))
        .at(
            40,
            "ann",
            Action::Command("scoreboard players get ann pots".into()),
        )
        .assert(|view| {
            let blocks = view.blocks("ann").join(" ");
            assert!(blocks.contains("potted_poppy"), "{blocks}");
            let said = view.messages("ann").join(" ");
            assert!(said.contains("ann has 1 [pots]"), "{said}");
        });
}
