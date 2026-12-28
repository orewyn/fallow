//! What a player sees of `/rotate`.

use crate::commands::{assert_said, said, two_players, typed};

#[test]
fn rotate_turns_entities_with_vanillas_words() {
    // Everyone stands at 0.5 64 0.5, so the positions give the angles.
    let lines = [
        "rotate bob 90 10",
        "rotate bob facing 0.5 64 -9.5",
        "rotate bob facing 10.5 74 0.5",
        "summon armor_stand 10.5 64 0.5",
        "rotate bob facing entity @e[type=armor_stand,limit=1]",
        "rotate @e[type=armor_stand,limit=1] facing entity bob eyes",
        // Only finds it when it turned west, towards bob, and up to the eyes.
        "kill @e[type=armor_stand,y_rotation=89..91,x_rotation=-10..-8]",
    ];
    typed(two_players(), 20, &lines).steps(160).assert(|view| {
        let said = said(view, "alice");
        assert_said(
            &said,
            &[
                "Rotated bob",
                "Rotated minecraft:armor_stand",
                "Killed minecraft:armor_stand",
            ],
        );
        let turns: Vec<&str> = view
            .log()
            .of_kind("teleport")
            .into_iter()
            .filter(|o| o.subject == "bob")
            .map(|o| o.value.as_str())
            .collect();
        // South is 0 and up is negative: north, then east and 45 degrees up, then east.
        for look in ["90.0,10.0", "-180.0,0.0", "-90.0,-45.0", "-90.0,0.0"] {
            let expected = format!("looking {look}");
            assert!(
                turns.iter().any(|t| t.ends_with(&expected)),
                "{look}: {turns:?}"
            );
        }
    });
}
