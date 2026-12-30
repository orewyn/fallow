//! What a tamed mob does for its owner: whom it goes for, and the collar that they dye.

use crate::Foods;
use alloc::borrow::ToOwned;
use alloc::vec;
use alloc::vec::Vec;
use orewyn::chunks::Vec3;

use orewyn::chunks::mobs::{
    ClickAnswer, MobBatch, MobClick, MobMind, MobNear, MobPeer, MobSense, MobSenses, MobTarget,
};

use super::super::side::{Clash, Foe, take_sides};
use super::{Floor, Mind, alone, holding};
use crate::animals::WOLF;

const OWNER: Vec3 = Vec3::new(3.5, 63.0, 0.5);
const OTHER: Vec3 = Vec3::new(9.5, 63.0, 0.5);

fn pet(number: u64, owner: Option<Vec3>) -> MobSense {
    MobSense {
        number,
        id: 100 + u128::from(number),
        kind: "wolf".to_owned(),
        owner,
        ..MobSense::default()
    }
}

/// Who each mob takes to have hit it after `foe` met the owner.
fn sides(mobs: Vec<MobSense>, foe: Foe) -> Vec<Option<u128>> {
    let other = orewyn::chunks::mobs::MobPlayer {
        id: 2,
        ..holding("", OTHER.x)
    };
    let mut batch = MobBatch {
        players: vec![holding("", OWNER.x), other],
        mobs,
        ..MobBatch::default()
    };
    // The owner has moved a step since the hit.
    let owner = [OWNER.x + 1.0, OWNER.y, OWNER.z];
    take_sides(
        &mut batch,
        &[Clash {
            owner: owner.into(),
            foe,
        }],
    );
    batch.mobs.iter().map(|m| m.hurt_by).collect()
}

#[test]
fn a_pet_takes_the_side_of_its_owner_and_a_sitting_or_wild_one_does_not() {
    let sitting = MobSense {
        sitting: true,
        ..pet(2, Some(OWNER))
    };
    let mobs = vec![
        pet(1, Some(OWNER)),
        sitting,
        pet(3, None),
        pet(4, Some(OTHER)),
    ];

    assert_eq!(sides(mobs, Foe::Mob(50)), [Some(50), None, None, None]);
    assert_eq!(
        sides(vec![pet(1, Some(OWNER))], Foe::Player(OTHER)),
        [Some(2)]
    );
}

#[test]
fn a_pet_goes_for_no_other_pet_of_its_owner() {
    let mobs = vec![pet(1, Some(OWNER)), pet(2, Some(OWNER))];

    assert_eq!(sides(mobs, Foe::Mob(102)), [None, None]);
}

#[test]
fn it_goes_for_a_mob_that_is_near_it_but_not_for_a_creeper() {
    for (kind, goes) in [("skeleton", true), ("creeper", false), ("ghast", false)] {
        let near = [MobNear {
            id: 50,
            kind: kind.to_owned(),
            feet: OTHER,
            in_love: false,
        }];
        let senses = MobSenses {
            near: &near,
            hurt_by: Some(50),
            ..alone()
        };

        let action = Mind::new(WOLF, 7, &Foods::default()).tick(senses, &mut Floor::default());

        assert_eq!(action.target == MobTarget::Entity(50), goes, "{kind}");
    }
}

#[test]
fn its_owner_dyes_its_collar_and_nobody_else_does() {
    let players = [holding("", OWNER.x)];
    let click = MobClick {
        player: 1,
        item: "minecraft:blue_dye".to_owned(),
    };
    let tick = |mind: &mut Mind, owner| {
        let senses = MobSenses {
            players: &players,
            owner,
            tamed: true,
            clicked: Some(&click),
            ..alone()
        };
        mind.tick(senses, &mut Floor::default())
    };
    let mut mind = Mind::new(WOLF, 7, &Foods::default());

    assert_eq!(tick(&mut mind, Some(OTHER)).answer, None);
    let dyed = tick(&mut mind, Some(OWNER));
    assert_eq!(dyed.answer, Some(ClickAnswer::Use));
    assert!(!dyed.looks.is_empty());
    // The collar has that colour already.
    assert_eq!(tick(&mut mind, Some(OWNER)).answer, None);
}

#[test]
fn only_a_tamed_wolf_has_a_pup() {
    let peers = [MobPeer {
        id: 2,
        feet: [1.5, 63.0, 0.5].into(),
        baby: false,
        in_love: true,
    }];
    for tamed in [true, false] {
        let mut mind = Mind::new(WOLF, 7, &Foods::default());
        let mated = (0..200).any(|_| {
            let senses = MobSenses {
                peers: &peers,
                in_love: true,
                tamed,
                ..alone()
            };
            mind.tick(senses, &mut Floor::default()).mate.is_some()
        });
        assert_eq!(mated, tamed);
    }
}
