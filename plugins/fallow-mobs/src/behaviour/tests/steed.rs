//! What the mind of a mount does that the mind of another animal does not.

use alloc::vec;
use alloc::vec::Vec;

use orewyn::chunks::mobs::{MobAction, MobAttributes, MobMind, MobNear, MobSenses};
use orewyn::chunks::ticks::TickRandom;

use super::{Floor, alone};
use crate::animals::{DONKEY, HORSE};
use crate::behaviour::steed::{SteedMind, heredity};

/// The first tick on which the wild horse of `seed` gives in to its rider, and how often it
/// threw them off before.
fn breaks_in(seed: u64) -> (usize, usize) {
    let mut mind = SteedMind::new(&HORSE, seed);
    let mut floor = Floor::default();
    let mut throws = 0;
    for tick in 0..20_000 {
        let senses = MobSenses {
            riders: &[9],
            ..alone()
        };
        let action = mind.tick(senses, &mut floor);
        throws += usize::from(action.throws);
        if action.tames {
            return (tick, throws);
        }
    }
    panic!("it never gave in")
}

#[test]
fn a_wild_horse_throws_its_rider_off_until_it_gives_in() {
    for seed in 0..50 {
        let (_, throws) = breaks_in(seed);
        // It never gives in at the first try, and always by the twentieth.
        assert!((1..=20).contains(&throws), "{seed}: {throws}");
    }
}

#[test]
fn a_tamed_horse_throws_nobody() {
    let mut mind = SteedMind::new(&HORSE, 3);
    let mut floor = Floor::default();
    let ridden = MobSenses {
        riders: &[9],
        tamed: true,
        ..alone()
    };

    let threw = (0..2_000).any(|_| mind.tick(ridden, &mut floor).throws);

    assert!(!threw);
}

fn first(steed_seed: u64, senses: &MobSenses<'_>) -> MobAttributes {
    let mut mind = SteedMind::new(&HORSE, steed_seed);
    let action = mind.tick(*senses, &mut Floor::default());
    action.attributes.expect("its values")
}

#[test]
fn each_horse_has_a_speed_jump_and_health_of_its_own() {
    let all: Vec<MobAttributes> = (0..200).map(|seed| first(seed, &alone())).collect();

    for a in &all {
        assert!(
            (heredity::SPEED[0]..=heredity::SPEED[1]).contains(&a.speed),
            "{a:?}"
        );
        assert!(
            (heredity::JUMP[0]..=heredity::JUMP[1]).contains(&a.jump),
            "{a:?}"
        );
        assert!((15.0..=30.0).contains(&a.health) && a.is_valid(), "{a:?}");
    }
    assert!(all.iter().any(|a| a.speed < all[0].speed));
    assert!(all.iter().any(|a| a.speed > all[0].speed));
}

#[test]
fn a_foal_takes_after_its_parents() {
    let fast = MobAttributes {
        speed: 0.33,
        jump: 0.98,
        health: 29.0,
        strength: 0,
    };
    let born = MobSenses {
        parents: Some([fast, fast]),
        ..alone()
    };
    let foals: Vec<MobAttributes> = (0..200).map(|seed| first(seed, &born)).collect();
    let mut random = TickRandom::new(&[1]);
    let new: f64 = (0..200)
        .map(|_| heredity::drawn(None, &mut random).speed)
        .sum();

    let speed: f64 = foals.iter().map(|a| a.speed).sum();
    assert!(speed > new + 10.0, "{speed} against {new}");
    assert!(
        foals
            .iter()
            .all(|a| a.speed <= heredity::SPEED[1] && a.health <= 30.0)
    );
}

/// What a horse in love does once it stood by a donkey in love for a while.
fn courts(kind: &str) -> Vec<MobAction> {
    let near = vec![MobNear {
        id: 2,
        kind: kind.into(),
        feet: [1.5, 63.0, 0.5].into(),
        in_love: true,
    }];
    let mut mind = SteedMind::new(&HORSE, 4);
    let mut floor = Floor::default();
    let senses = MobSenses {
        in_love: true,
        tamed: true,
        near: &near,
        ..alone()
    };
    (0..100).map(|_| mind.tick(senses, &mut floor)).collect()
}

#[test]
fn a_horse_and_a_donkey_have_a_mule() {
    let born = courts("donkey").into_iter().find(|a| a.mate.is_some());

    let born = born.expect("a mate");
    assert_eq!((born.mate, born.baby.as_deref()), (Some(2), Some("mule")));
}

#[test]
fn a_horse_does_not_court_a_cow() {
    assert!(courts("cow").iter().all(|a| a.mate.is_none()));
}

#[test]
fn a_donkey_keeps_the_pace_of_its_kind() {
    let mut mind = SteedMind::new(&DONKEY, 1);

    let action = mind.tick(alone(), &mut Floor::default());

    let a = action.attributes.expect("its values");
    assert!((a.speed - 0.175).abs() < 1e-9 && (a.jump - 0.5).abs() < 1e-9);
}
