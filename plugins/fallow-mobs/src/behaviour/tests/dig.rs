use orewyn::chunks::mobs::{MobForage, MobSurroundings};

use super::*;

/// The ticks at which a mob that is told of `place` and stands on it lays.
fn finds(place: BlockPos, ticks: usize) -> Vec<usize> {
    let mut mind = Mind::new(
        Animal {
            digs: true,
            ..ANIMAL
        },
        7,
        &Foods::default(),
    );
    let found = MobSurroundings {
        flower: Some(place),
        hive: None,
    };
    let senses = MobSenses {
        forage: Some(MobForage {
            found: Some(found),
            ..MobForage::default()
        }),
        ..alone()
    };
    let mut floor = Floor::default();
    (0..ticks)
        .filter(|_| mind.tick(senses, &mut floor).lays)
        .collect()
}

#[test]
fn it_digs_once_at_a_place_that_it_remembers() {
    let found = finds([0, 62, 0].into(), 30_000);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0] < 300, "{found:?}");
}

#[test]
fn it_digs_nothing_at_a_place_that_it_cannot_get_to() {
    assert!(finds([8, 62, 8].into(), 2_000).is_empty());
}
