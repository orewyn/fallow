//! What players see of the commands with a permission plugin: an allowance and a denial of a
//! command hold, and `execute run` and `return run` neither get round a denial nor give more.

use orewyn::test::prelude::*;

use crate::commands::{said, two_players};

const RAIN: &str = "Set the weather to rain";
const CLEAR: &str = "Set the weather to clear";

/// Alice, an operator, and bob, with what `/permit` set for each.
fn permitted(alice: &str, bob: &str) -> Scenario {
    two_players()
        .sibling("fallow-example-permissions")
        .console(1, format!("permit alice {alice}").as_str())
        .console(2, format!("permit bob {bob}").as_str())
}

fn types(scenario: Scenario, step: u64, player: &str, line: &str) -> Scenario {
    scenario.at(step, player, Action::Command(line.into()))
}

#[test]
fn a_player_who_is_no_operator_runs_a_command_that_is_allowed_and_no_other() {
    let scenario = permitted(
        "orewyn:nothing",
        "fallow:command.weather.clear orewyn:command.execute orewyn:command.return",
    );
    let scenario = types(scenario, 10, "bob", "weather clear");
    let scenario = types(scenario, 20, "bob", "weather rain");
    let scenario = types(scenario, 30, "bob", "execute run weather rain");
    let scenario = types(scenario, 40, "bob", "return run weather rain");
    scenario.steps(60).assert(|view| {
        let said = said(view, "bob");
        assert!(said.contains(CLEAR), "{said}");
        assert!(!said.contains(RAIN), "{said}");
    });
}

#[test]
fn an_operator_is_refused_a_command_that_is_denied() {
    let scenario = permitted("-fallow:command.weather.rain", "orewyn:nothing");
    let scenario = types(scenario, 10, "alice", "weather rain");
    let scenario = types(scenario, 20, "alice", "execute run weather rain");
    let scenario = types(scenario, 30, "alice", "return run weather rain");
    let scenario = types(scenario, 40, "alice", "weather clear");
    scenario.steps(60).assert(|view| {
        let said = said(view, "alice");
        assert!(!said.contains(RAIN), "{said}");
        assert!(said.contains(CLEAR), "{said}");
    });
}

#[test]
fn a_function_that_a_player_calls_keeps_what_is_denied_to_the_player() {
    let pack = permitted("-fallow:command.fill", "orewyn:nothing").data_pack(
        "data/t/function/build.mcfunction",
        "fill 1 64 1 1 64 1 minecraft:stone\nsetblock 3 64 3 minecraft:dirt",
    );
    types(pack, 10, "alice", "function t:build")
        .observe_block(30, "alice", 1, 64, 1)
        .observe_block(30, "alice", 3, 64, 3)
        .steps(32)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen[0].contains("air"), "the denied fill ran: {seen:?}");
            assert!(seen[1].contains("dirt"), "the function ran: {seen:?}");
        });
}
