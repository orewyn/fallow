//! A turtle helmet holds 10 seconds of Water Breathing ready, which run down under water.

use orewyn::test::prelude::*;

/// Ann on the floor, with `/item` and `/data`.
fn field() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .sibling("fallow-commands")
        .arena()
        .keep_players()
        .player("Ann")
        .operator("Ann", 4)
}

/// Asks at `step` for the Water Breathing of Ann, which `/data` tells her.
fn asks(scenario: Scenario, step: u64) -> Scenario {
    let command = "data get entity Ann active_effects[{id:\"minecraft:water_breathing\"}]";
    scenario.at(step, "Ann", Action::Command(command.into()))
}

/// A message without its colour tags, such as `[gold]`.
fn plain(message: &str) -> String {
    let colors = ["[aqua]", "[gold]", "[green]", "[gray]", "[red]"];
    colors
        .iter()
        .fold(message.to_owned(), |m, c| m.replace(c, ""))
}

/// What Ann hears, after the run.
fn heard(scenario: Scenario, steps: u64) -> Vec<String> {
    let mut heard = Vec::new();
    scenario
        .steps(steps)
        .assert(|view| heard = view.messages("Ann").iter().map(|m| plain(m)).collect());
    heard
}

/// The ticks that an answer of `/data` says are left.
fn left(answer: &str) -> u32 {
    let after = answer.split("duration: ").nth(1);
    let digits = after.map(|a| {
        a.chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
    });
    let ticks = digits.and_then(|d| d.parse().ok());
    ticks.unwrap_or_else(|| panic!("no duration in {answer}"))
}

#[test]
fn water_breathing_runs_down_only_under_water() {
    let scenario = field().console(2, "item replace entity Ann armor.head with turtle_helmet");
    let scenario = asks(scenario, 20).console(25, "fill -2 64 -2 2 66 2 water");
    // A step is three ticks or more, and the effect lasts 200.
    let scenario = asks(asks(asks(scenario, 35), 45), 130);
    let heard = heard(scenario, 140);
    let answers: Vec<&String> = heard.iter().filter(|m| !m.contains("Server:")).collect();
    let [dry, wet, later, gone] = answers[..] else {
        panic!("{heard:?}");
    };
    assert!(left(dry) >= 190, "{dry}");
    assert!(
        dry.contains("show_icon: 1b") && dry.contains("show_particles: 0b"),
        "{dry}"
    );
    assert!(left(wet) < left(dry), "{wet}");
    assert!(left(later) < left(wet), "{later}");
    assert!(!gone.contains("duration"), "{gone}");
}

#[test]
fn another_helmet_gives_nothing() {
    let scenario = field().console(2, "item replace entity Ann armor.head with iron_helmet");
    let heard = heard(asks(scenario, 20), 25);
    assert!(!heard.iter().any(|m| m.contains("duration")), "{heard:?}");
}
