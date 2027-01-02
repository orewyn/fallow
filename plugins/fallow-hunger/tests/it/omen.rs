//! An ominous bottle gives Bad Omen at its level, breaks with a sound, and is gone.

use orewyn::test::{Action, Scenario};

#[test]
fn an_ominous_bottle_gives_bad_omen_at_its_level_and_is_gone() {
    // The third level, which only `/effect` can tell here: an omen of one second does not
    // take the place of one of the same level, and one of a higher level does. The last word
    // hides the particles, as the bottle does: an omen that shows them would be a change.
    let give =
        |amplifier: u8| Action::Command(format!("effect give Ann bad_omen 1 {amplifier} true"));
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .operator("Ann", 2)
        .console(1, "give Ann ominous_bottle[ominous_bottle_amplifier=2]")
        .at(10, "Ann", Action::UseItem(0.0, 0.0))
        // The drink takes 32 ticks, three ticks a step.
        .at(40, "Ann", give(2))
        .at(43, "Ann", give(3))
        .at(
            46,
            "Ann",
            Action::Command("clear Ann ominous_bottle 0".into()),
        )
        .steps(55)
        .assert(|view| {
            let said = view.messages("Ann");
            let refused = said
                .iter()
                .filter(|m| m.contains("Unable to apply"))
                .count();
            assert_eq!(refused, 1, "{said:?}");
            assert!(
                said.iter()
                    .any(|m| m.contains("Applied effect bad_omen to Ann")),
                "{said:?}"
            );
            assert!(
                said.iter().any(|m| m.starts_with("No items were found")),
                "{said:?}"
            );
            let sounds = view.log().of_kind("sound");
            assert!(
                sounds.iter().any(|o| o.subject == "Ann"
                    && o.value
                        .starts_with("minecraft:item.ominous_bottle.dispose ")),
                "{sounds:?}"
            );
        });
}
