//! A shy animal: a player who moves fast scares it off its fish until it is tamed.

use crate::Foods;
use orewyn::chunks::BlockPos;
use orewyn::chunks::mobs::{MobPlayer, MobSenses};

use super::{ANIMAL, Animal, Floor, Mind, MobMind, alone, holding};

const SHY: Animal = Animal {
    hostile: None,
    shy: true,
    ..ANIMAL
};

/// Whether the first block that it walked to was the player's at `x = 4`, and whether it was
/// farther from there than the 4 blocks that it starts at.
fn walks(tamed: bool, frightening: bool) -> (bool, bool) {
    let player = [MobPlayer {
        frightening,
        ..holding("minecraft:wheat", 4.5)
    }];
    // Dry, as one that runs takes no block of water.
    let mut floor = Floor::default();
    let mut mind = Mind::new(SHY, 7, &Foods::default());
    for _ in 0..400 {
        let senses = MobSenses {
            tamed,
            players: &player,
            ..alone()
        };
        mind.tick(senses, &mut floor);
    }
    let first = floor.asked.first().copied();
    let towards = first == Some([4, 63, 0].into());
    let away = first.is_some_and(|BlockPos { x, z, .. }| (x - 4).pow(2) + z * z > 16);
    (towards, away)
}

#[test]
fn it_comes_to_food_and_runs_from_one_who_moves_fast() {
    assert_eq!(walks(false, false), (true, false));
    assert_eq!(walks(false, true), (false, true));
    // A tamed one minds no haste.
    assert_eq!(walks(true, true), (true, false));
}
