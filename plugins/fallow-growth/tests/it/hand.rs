//! What players see of berries that they pick and of tips that they shear.

use orewyn::test::prelude::*;

const CLICK: u64 = 20;
const DONE: u64 = 80;

/// A survival player who holds `held`, beside `block` on the floor, with stone above it for
/// what hangs.
fn beside(held: &str, block: &str) -> Scenario {
    let scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("ann")
        .operator("ann", 4)
        .console(1, "gamemode survival ann")
        .console(1, "tp ann 0.5 64 0.5")
        .console(2, "setblock 1 65 0 stone")
        .console(3, &format!("setblock 1 64 0 {block}"))
        .observe_block(DONE - 1, "ann", 1, 64, 0)
        .steps(DONE);
    if held.is_empty() {
        scenario
    } else {
        scenario.console(3, &format!("give ann {held}"))
    }
}

fn click(scenario: Scenario) -> Scenario {
    scenario.at(CLICK, "ann", Action::Use(1, 64, 0, Face::North))
}

/// Asks, with a count of 0, how many of `item` the player holds, and expects `said`.
fn then(scenario: Scenario, item: &str, block: &str, said: &str) {
    let (block, said) = (format!(" minecraft:{block}"), said.to_owned());
    scenario
        .at(60, "ann", Action::Command(format!("clear @s {item} 0")))
        .assert(move |view| {
            let seen = view.blocks("ann").join(" ");
            assert!(seen.contains(&block), "{seen}");
            let messages = view.messages("ann").join(" ");
            assert!(messages.contains(&said), "{messages}");
        });
}

#[test]
fn a_hand_picks_a_sweet_berry_bush() {
    // Two or three berries at age 3, one or two at age 2.
    for age in [2, 3] {
        let scenario = click(beside("", &format!("sweet_berry_bush[age={age}]")));
        then(
            scenario,
            "sweet_berries",
            "sweet_berry_bush[age=1]",
            "Found ",
        );
    }
}

#[test]
fn a_young_bush_keeps_its_age_and_bone_meal_grows_one_that_could_be_picked() {
    let young = click(beside("", "sweet_berry_bush[age=1]"));
    then(
        young,
        "sweet_berries",
        "sweet_berry_bush[age=1]",
        "No items",
    );
    let fed = click(beside("bone_meal", "sweet_berry_bush[age=2]"));
    then(fed, "sweet_berries", "sweet_berry_bush[age=3]", "No items");
}

#[test]
fn a_hand_picks_glow_berries_from_a_tip_and_from_its_plant() {
    for vine in ["cave_vines", "cave_vines_plant"] {
        let scenario = beside("", &format!("{vine}[berries=true]"));
        // The plant stays a plant only with its head below it.
        let scenario = if vine == "cave_vines_plant" {
            scenario.console(3, "setblock 1 63 0 cave_vines")
        } else {
            scenario
        };
        let scenario = click(scenario);
        let bare = if vine == "cave_vines" {
            "cave_vines[age=0,berries=false]"
        } else {
            "cave_vines_plant[berries=false]"
        };
        then(scenario, "glow_berries", bare, "Found 1 matching item");
    }
}

#[test]
fn shears_stop_the_growth_of_each_tip() {
    for (vine, grown) in [
        ("kelp", "kelp[age=25]"),
        ("cave_vines", "cave_vines[age=25,berries=false]"),
        ("twisting_vines", "twisting_vines[age=25]"),
        ("weeping_vines", "weeping_vines[age=25]"),
    ] {
        let scenario = click(beside("shears", vine));
        then(scenario, "shears[damage=1]", grown, "Found 1 matching item");
    }
}

#[test]
fn a_sneaking_player_shears_too() {
    let scenario = beside("shears", "twisting_vines").at(10, "ann", Action::Sneak(true));
    then(
        click(scenario),
        "shears[damage=1]",
        "twisting_vines[age=25]",
        "Found 1 matching item",
    );
}

#[test]
fn shears_leave_a_grown_tip_and_keep_their_edge() {
    let scenario = click(beside("shears", "weeping_vines[age=25]"));
    then(
        scenario,
        "shears[damage=1]",
        "weeping_vines[age=25]",
        "No items",
    );
}
