//! What a player sees of `/effect` on mobs and with an effect tag.

use orewyn::test::prelude::*;

use crate::commands::{alice, assert_said, said, typed};

#[test]
fn effect_acts_on_mobs_as_on_players() {
    let cow = "@e[type=cow]";
    let lines = [
        "summon cow 3.5 64 0.5".to_owned(),
        format!("effect give {cow} minecraft:speed 30"),
        format!("effect give {cow} minecraft:speed 5"),
        format!("effect clear {cow} minecraft:speed"),
        format!("effect clear {cow}"),
        "effect give alice minecraft:poison".to_owned(),
    ];
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    // Only a plugin that runs the mobs gives them health, without which they hold no effect.
    let scenario = alice().sibling("fallow-mobs").mobs("fallow:mobs");
    typed(scenario, 20, &lines).steps(140).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Applied 1 effect(s) to minecraft:cow",
                "Unable to apply 1 effect(s) (minecraft:cow is either immune",
                "Removed 1 effect(s) from minecraft:cow",
                "Target has no effects to remove",
                "Applied 1 effect(s) to alice",
            ],
        );
    });
}

#[test]
fn effect_takes_the_tags_of_data_packs() {
    let pack = alice().data_pack(
        "data/acme/tags/mob_effect/bad.json",
        r#"{"values":["minecraft:poison","minecraft:weakness"]}"#,
    );
    let lines = [
        "effect give alice #acme:bad 30",
        "effect give alice speed",
        "effect clear alice #acme:bad",
    ];
    typed(pack, 20, &lines).steps(80).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Applied 2 effect(s) to alice",
                "Removed 2 effect(s) from alice",
            ],
        );
    });
}
