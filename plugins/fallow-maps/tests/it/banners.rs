//! A filled map used on a banner.

use orewyn::test::{Action, Face, Scenario, View};

/// The map decoration type `minecraft:banner_red`.
const RED: &str = "marker=24,";

/// Whether Ann was sent the marker of the red banner with its name, at a step.
fn marked(view: &View, from: u64, to: u64) -> Option<bool> {
    let log = view.log();
    let last = log
        .of_kind("map-data")
        .into_iter()
        .filter(|o| o.subject == "Ann" && (from..to).contains(&o.step))
        .filter(|o| o.value.contains("marker="))
        .last()?;
    Some(last.value.contains(RED) && last.value.contains("Home"))
}

#[test]
fn a_map_used_on_a_banner_marks_it_and_used_again_takes_the_mark_off() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .console(1, "give Ann minecraft:map")
        .at(3, "Ann", Action::UseItem(0.0, 0.0))
        .console(6, "setblock 2 64 0 minecraft:red_banner{CustomName:'Home'}")
        .at(10, "Ann", Action::Use(2, 64, 0, Face::Up))
        .at(30, "Ann", Action::Use(2, 64, 0, Face::Up))
        .steps(50)
        .assert(|view| {
            assert_eq!(marked(view, 10, 30), Some(true), "{:?}", view.log());
            assert_eq!(marked(view, 30, 60), Some(false), "{:?}", view.log());
        });
}
