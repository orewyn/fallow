//! A shy animal: a player who moves fast scares it off its fish until it is tamed.

use orewyn::chunks::mobs::{MobPlayer, MobSenses};

use super::{ANIMAL, Animal, Floor, Mind, MobMind, alone, holding};

const SHY: Animal = Animal {
    shy: true,
    ..ANIMAL
};

/// Whether it walked towards the player at `x = 4`, and whether away, in 400 ticks in which it
/// could not stroll far enough to matter.
fn walks(tamed: bool, frightening: bool) -> (bool, bool) {
    let player = [MobPlayer {
        frightening,
        ..holding("minecraft:wheat", 4.5)
    }];
    let mut floor = Floor {
        flooded: true,
        ..Floor::default()
    };
    let mut mind = Mind::new(SHY, 7);
    for _ in 0..400 {
        let senses = MobSenses {
            tamed,
            players: &player,
            ..alone()
        };
        mind.tick(senses, &mut floor);
    }
    let towards = floor.asked.contains(&[4, 63, 0]);
    // Farther from the block of the player than the 4 blocks that it starts at.
    let away = floor
        .asked
        .iter()
        .any(|&[x, _, z]| (x - 4).pow(2) + z * z > 16);
    (towards, away)
}

#[test]
fn it_comes_to_food_and_runs_from_one_who_moves_fast() {
    assert_eq!(walks(false, false), (true, false));
    assert_eq!(walks(false, true), (false, true));
    // A tamed one minds no haste.
    assert_eq!(walks(true, true), (true, false));
}
