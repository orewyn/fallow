//! What a player sees of `/swing`. Orewyn's tests hold what a client sees of a swing.

use crate::commands::{assert_said, said, two_players, typed};

#[test]
fn swing_answers_with_vanillas_words() {
    let lines = [
        "swing",
        "swing bob offhand stab 20",
        "swing bob mainhand none",
        "summon armor_stand 10.5 64 0.5",
        "loot spawn 12.5 64 0.5 loot minecraft:blocks/dirt",
        "swing @e[type=item]",
        "swing @e",
        "swing bob mainhand whack 0",
    ];
    typed(two_players(), 20, &lines).steps(180).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Made alice swing an arm",
                "Made bob swing an arm",
                "No living entities were found to swing",
                // Alice, bob and the armour stand, but not the dropped item.
                "Made 3 entities swing their arms",
                "The tick count must not be less than 1",
            ],
        );
    });
}
