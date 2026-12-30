//! A bat under the floor of the hand-drawn world, which is a ceiling from below.

use orewyn::chunks::Vec3;
use orewyn::chunks::mobs::{Jet, MobAction, MobMind, MobSenses};

use super::{Floor, MobPlayer, alone, holding};
use crate::behaviour::FlitMind;

/// Feet that hang under the block at y = 62.
const HANGING: Vec3 = Vec3::new(0.5, 61.1, 0.5);
/// Feet with no block above, as when the block of a hanging bat goes.
const OPEN: Vec3 = Vec3::new(0.5, 64.1, 0.5);

fn tick(mind: &mut FlitMind, feet: Vec3, players: &[MobPlayer], hurt: bool) -> MobAction {
    let senses = MobSenses {
        feet,
        size: [0.5, 0.9, 0.45],
        players,
        hurt,
        ..alone()
    };
    mind.tick(senses, &mut Floor::default())
}

/// A bat that hung for a tick, and so has taken off from nothing yet.
fn hanging() -> FlitMind {
    let mut mind = FlitMind::new(7);
    assert_eq!(tick(&mut mind, HANGING, &[], false).level_event, None);
    mind
}

#[test]
fn it_is_heard_once_when_a_player_wakes_it_or_its_block_goes() {
    let near = [holding("minecraft:stick", 1.5)];
    for (feet, players) in [(HANGING, &near[..]), (OPEN, &[])] {
        let mut mind = hanging();

        let woken = tick(&mut mind, feet, players, false);
        let flying = tick(&mut mind, feet, players, false);

        assert_eq!(woken.level_event, Some(1025));
        assert_eq!(flying.level_event, None);
    }
}

#[test]
fn a_hurt_one_takes_off_without_a_sound() {
    let mut mind = hanging();

    let action = tick(&mut mind, HANGING, &[], true);

    assert!(matches!(action.jet, Some(Jet::Push(_))));
    assert_eq!(action.level_event, None);
}

#[test]
fn it_steers_its_velocity_as_vanillas_bat_does() {
    let mut mind = FlitMind::new(7);

    let action = tick(&mut mind, OPEN, &[], false);

    let Some(Jet::Push(Vec3 { x, y, z })) = action.jet else {
        panic!("no velocity: {action:?}");
    };
    // A tenth of the way from rest to 0.5 along the ground and 0.7 up or down.
    for (got, full) in [(x, 0.05), (y, 0.07), (z, 0.05)] {
        assert!((got.abs() - full).abs() < 1.0e-6, "{got}");
    }
    assert_eq!(action.drive.flight, None);
}
