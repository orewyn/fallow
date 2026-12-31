//! What players see: a dragon egg that is clicked or punched jumps away, a plant that goes into
//! a pot and a slice of cake are counted, and shears carve a pumpkin. The recorded cases hold
//! what the pots, cakes and candles do.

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

/// Takes the statistic `key` of ann into the objective `seen`, which `asks` reads back.
fn counted(scenario: Scenario, key: &str) -> Scenario {
    scenario
        // Orewyn has no `/scoreboard` and no `/effect`: the plugin `fallow:commands` does.
        .sibling("fallow-commands")
        .operator("ann", 4)
        .console(
            3,
            &format!("scoreboard objectives add seen minecraft.custom:minecraft.{key}"),
        )
}

fn asks(scenario: Scenario, at: u64) -> Scenario {
    scenario.at(
        at,
        "ann",
        Action::Command("scoreboard players get ann seen".into()),
    )
}

#[test]
fn a_hungry_player_eats_a_slice_which_is_counted() {
    let (x, y, z) = BLOCK;
    let cake = counted(beside("survival", "minecraft:cake"), "eat_cake_slice")
        .console(4, "effect give ann minecraft:hunger 1 255")
        .at(40, "ann", Action::Use(x, y, z, Face::Up));
    asks(cake, 50).assert(|view| {
        let blocks = view.blocks("ann").join(" ");
        assert!(blocks.contains("cake[bites=1]"), "{blocks}");
        let said = view.messages("ann").join(" ");
        assert!(said.contains("ann has 1 [seen]"), "{said}");
    });
}

#[test]
fn shears_carve_a_pumpkin_towards_the_clicked_side() {
    let (x, y, z) = BLOCK;
    let pumpkin = beside("survival", "minecraft:pumpkin")
        .console(3, "give ann minecraft:shears")
        .at(20, "ann", Action::Use(x, y, z, Face::West));
    stays(pumpkin, "carved_pumpkin[facing=west]");
}
