//! What a player sees of `/teleport`.

use crate::commands::{assert_said, said, two_players, typed};

#[test]
fn teleport_moves_any_entity_and_turns_it() {
    // Everyone stands at 0.5 64 0.5, so the positions give the angles.
    let lines = [
        "summon pig 3.5 64 0.5",
        // West of where it lands, so that it turns west.
        "tp @e[type=pig] 10.5 64 0.5 facing 0.5 64 0.5",
        "kill @e[type=pig,x=10,y=64,z=0,dx=1,dy=1,dz=1,y_rotation=89..91]",
        "summon armor_stand 3.5 64 0.5",
        "tp @e[type=armor_stand] 0.5 64 10.5 facing entity bob eyes",
        // North, and down from the height of the stand's feet to bob's eyes: up.
        "kill @e[type=armor_stand,x=0,y=64,z=10,dx=1,dy=1,dz=1,x_rotation=-10..-8]",
        "tp bob 20.5 64 0.5 45 0",
        "summon pig 3.5 64 0.5",
        "tp @e[type=pig] bob",
        "kill @e[type=pig,x=20,y=64,z=0,dx=1,dy=1,dz=1,y_rotation=44..46]",
        "tp bob 0 40000000 0",
    ];
    typed(two_players(), 20, &lines).steps(240).assert(|view| {
        let said = said(view, "alice");
        assert_said(
            &said,
            &[
                "Teleported minecraft:pig to 10.500000, 64.000000, 0.500000",
                "Teleported minecraft:pig to bob",
                "Invalid position for teleportation",
            ],
        );
        assert_eq!(said.matches("Killed minecraft:pig").count(), 2, "{said}");
        assert_said(&said, &["Killed minecraft:armor_stand"]);
    });
}
