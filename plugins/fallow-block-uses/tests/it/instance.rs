//! What players see: a dragon egg that is clicked or punched jumps away, a plant that goes into
//! a pot and a slice of cake are counted, shears carve a pumpkin and a water cauldron washes. The
//! recorded cases hold what the pots, cakes, candles and cauldrons do.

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

/// Clicks a full water cauldron with `item` in the hand, and counts what `ann` then holds of
/// `clean`, as `/clear` with a count of 0 does.
fn washed(item: &str, clean: &str) {
    let (x, y, z) = BLOCK;
    let count = format!("clear @s {clean} 0");
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("ann")
        .operator("ann", 4)
        .console(1, "gamemode survival ann")
        .console(1, "tp ann 0.5 64 0.5")
        .console(2, &format!("setblock {x} {y} {z} water_cauldron[level=3]"))
        .console(3, &format!("give ann {item}"))
        .at(20, "ann", Action::Use(x, y, z, Face::Up))
        .at(40, "ann", Action::Command(count))
        .observe_block(DONE - 1, "ann", x, y, z)
        .steps(DONE)
        .assert(|view| {
            let said = view.messages("ann").join(" ");
            assert!(said.contains("Found 1 matching item"), "{said}");
            let blocks = view.blocks("ann").join(" ");
            assert!(blocks.contains("level=2"), "{blocks}");
        });
}

#[test]
fn washing_takes_the_dye_off_armour() {
    // The default colour of a leather helmet that carries no dye is none at all.
    washed(
        "leather_helmet[dyed_color=11546150,custom_name='Hat']",
        "leather_helmet[!dyed_color,custom_name='Hat']",
    );
}

#[test]
fn washing_takes_the_top_pattern_off_a_banner() {
    let bottom = r#"{pattern:"stripe_top",color:"red"}"#;
    let top = r#"{pattern:"cross",color:"blue"}"#;
    washed(
        &format!("white_banner[banner_patterns=[{bottom},{top}]]"),
        &format!("white_banner[banner_patterns=[{bottom}]]"),
    );
}

#[test]
fn washing_takes_the_colour_off_a_shulker_box_and_keeps_its_name() {
    washed(
        "red_shulker_box[custom_name='Tools']",
        "shulker_box[custom_name='Tools']",
    );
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
    // Orewyn has no hunger of its own.
    let cake = counted(beside("survival", "minecraft:cake"), "eat_cake_slice")
        .sibling("fallow-hunger")
        .console(4, "effect give ann minecraft:hunger 1 255")
        .at(40, "ann", Action::Use(x, y, z, Face::Up));
    asks(cake, 50).assert(|view| {
        let blocks = view.blocks("ann").join(" ");
        eprintln!("DBG {:?}", view.log());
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
