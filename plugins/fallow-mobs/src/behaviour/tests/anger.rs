//! Whom one that fights back is angry at, for how long, and whom a hurt one calls.

use alloc::borrow::ToOwned;
use alloc::vec;
use alloc::vec::Vec;
use orewyn::chunks::Vec3;

use orewyn::chunks::mobs::{MobBatch, MobPlayer, MobSense, MobSenses, MobTarget};
use orewyn::chunks::ticks::TickRandom;

use super::super::grudge::Grudge;
use super::super::pack::call_packs;
use super::{alone, holding};

/// The ticks for which `grudge` goes for the player 1 after one hit.
fn lasts(players: &[MobPlayer], owner: Option<Vec3>, seed: u64) -> usize {
    let mut grudge = Grudge::default();
    let mut random = TickRandom::new(&[seed]);
    let senses = |hurt_by| MobSenses {
        players,
        owner,
        hurt_by,
        ..alone()
    };
    let mut hit_by = Some(1);
    core::iter::from_fn(|| Some(grudge.tick(&senses(hit_by.take()), &mut random)))
        .take_while(|&target| target == MobTarget::Entity(1))
        .count()
}

#[test]
fn a_hit_makes_it_angry_for_20_to_39_seconds() {
    let player = [holding("", 3.5)];
    for seed in 0..50 {
        let ticks = lasts(&player, None, seed);
        assert!((400..=780).contains(&ticks), "{ticks}");
    }
}

#[test]
fn it_is_not_angry_at_its_owner_or_at_one_who_cannot_be_hurt() {
    let player = holding("", 3.5);
    assert_eq!(
        lasts(core::slice::from_ref(&player), Some(player.feet), 1),
        0
    );
    let harmless = MobPlayer {
        harmless: true,
        ..player
    };
    assert_eq!(lasts(&[harmless], None, 1), 0);
}

fn wolf(number: u64, x: f64) -> MobSense {
    MobSense {
        number,
        kind: "wolf".to_owned(),
        feet: [x, 63.0, 0.5].into(),
        ..MobSense::default()
    }
}

#[test]
fn a_hurt_wolf_calls_the_calm_wolves_near_it() {
    let victim = MobSense {
        hurt_by: Some(1),
        ..wolf(1, 0.5)
    };
    let cow = MobSense {
        kind: "cow".to_owned(),
        ..wolf(4, 1.5)
    };
    let mut batch = MobBatch {
        players: vec![holding("", 3.5)],
        mobs: vec![victim, wolf(2, 8.5), wolf(3, 30.5), cow],
        ..MobBatch::default()
    };

    call_packs(&mut batch);

    let called: Vec<_> = batch.mobs.iter().map(|m| m.hurt_by).collect();
    assert_eq!(called, [Some(1), Some(1), None, None]);
}

#[test]
fn a_tamed_wolf_calls_only_those_of_its_owner() {
    let owner = Some(Vec3::new(9.5, 63.0, 0.5));
    let tamed = |number, owner| MobSense {
        owner,
        ..wolf(number, 0.5)
    };
    let victim = MobSense {
        hurt_by: Some(1),
        ..tamed(1, owner)
    };
    let mut batch = MobBatch {
        players: vec![holding("", 3.5)],
        mobs: vec![victim, tamed(2, owner), tamed(3, None)],
        ..MobBatch::default()
    };

    call_packs(&mut batch);

    let called: Vec<_> = batch.mobs.iter().map(|m| m.hurt_by).collect();
    assert_eq!(called, [Some(1), Some(1), None]);
}
