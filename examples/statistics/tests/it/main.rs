//! The example on a real instance. `fallow:statistics` counts too, so what the
//! example adds stands on top of what every player has.

use orewyn::test::prelude::*;

#[test]
fn only_a_runner_of_the_course_is_counted_by_the_example() {
    let walk = Action::MoveTo(0.5, 64.0, 3.5);
    let back = Action::MoveTo(0.5, 64.0, 0.5);
    let ask = Action::Command("stat custom walk_one_cm".into());
    Scenario::new()
        .arena()
        .plugin_under_test()
        .sibling("fallow-statistics")
        .player("alice")
        .player("bob")
        .at(2, "alice", Action::Command("course".into()))
        .at(4, "alice", walk.clone())
        .at(4, "bob", walk)
        .at(5, "alice", back.clone())
        .at(5, "bob", back)
        .at(7, "alice", ask.clone())
        .at(7, "bob", ask)
        .steps(11)
        .assert(|view| {
            // The first move of a run says where it starts, so the second adds.
            let heard = view.messages("alice");
            assert!(heard.contains(&"custom walk_one_cm 900"), "{heard:?}");
            let heard = view.messages("bob");
            assert!(heard.contains(&"custom walk_one_cm 600"), "{heard:?}");
        });
}
