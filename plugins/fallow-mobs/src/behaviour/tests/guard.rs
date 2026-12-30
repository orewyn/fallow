//! A mob that guards its babies: whom it goes for, when it stands and what a baby does.

use crate::Foods;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use orewyn::chunks::Vec3;

use orewyn::chunks::mobs::{
    MobAction, MobBatch, MobLooks, MobMind, MobNear, MobPeer, MobPlayer, MobSense, MobSenses,
    MobTarget,
};
use orewyn::rays::{BlockHit, RayHit, Side};

use super::{Floor, alone, holding};
use crate::animals::POLAR_BEAR;
use crate::behaviour::{Mind, Sights};
use crate::kinds::Kind;

fn near_player(x: f64) -> [MobPlayer; 1] {
    [holding("minecraft:stick", x)]
}

/// The entry of what is near a mob that `Sights` adds for one that it sees.
fn seen(kind: &str, id: u128, x: f64) -> MobNear {
    MobNear {
        in_love: false,
        id,
        kind: format!("seen:{kind}"),
        feet: [x, 63.0, 0.5].into(),
    }
}

const CUB: MobPeer = MobPeer {
    id: 2,
    feet: Vec3::new(3.5, 63.0, 0.5),
    baby: true,
    in_love: false,
};

fn tick(mind: &mut Mind, senses: &MobSenses<'_>) -> MobAction {
    mind.tick(*senses, &mut Floor::default())
}

#[test]
fn a_bear_goes_for_a_player_near_its_cub_and_leaves_one_without() {
    let players = near_player(6.5);
    let senses = MobSenses {
        players: &players,
        ..alone()
    };
    let mut mind = Mind::new(POLAR_BEAR, 7, &Foods::default());
    assert_eq!(tick(&mut mind, &senses).target, MobTarget::Keep);
    let unseen = MobSenses {
        peers: &[CUB],
        ..senses
    };
    assert_eq!(tick(&mut mind, &unseen).target, MobTarget::Keep);
    let sight = [seen("player", players[0].id, 6.5)];
    let guarding = MobSenses {
        near: &sight,
        ..unseen
    };
    let chosen = MobTarget::Entity(players[0].id);
    assert_eq!(tick(&mut mind, &guarding).target, chosen);
    // It keeps them when the cub has gone.
    assert_eq!(tick(&mut mind, &senses).target, chosen);
}

#[test]
fn a_cub_goes_for_nobody_and_runs_when_hit() {
    let players = near_player(2.5);
    let hit = MobSenses {
        players: &players,
        baby: true,
        hurt: true,
        attacked: true,
        hurt_by: Some(players[0].id),
        peers: &[CUB],
        ..alone()
    };
    let mut floor = Floor::default();
    let action = Mind::new(POLAR_BEAR, 7, &Foods::default()).tick(hit, &mut floor);
    assert_eq!(action.target, MobTarget::Keep);
    assert!(action.drive.speed > 0.0, "{action:?}");
}

#[test]
fn a_bear_hunts_a_fox() {
    let fox = MobNear {
        in_love: false,
        id: 9,
        kind: "fox".into(),
        feet: [5.5, 63.0, 0.5].into(),
    };
    let near = [fox, seen("fox", 9, 5.5)];
    let senses = MobSenses {
        near: &near,
        ..alone()
    };
    let target = tick(&mut Mind::new(POLAR_BEAR, 7, &Foods::default()), &senses).target;
    assert_eq!(target, MobTarget::Entity(9));
}

#[test]
fn a_bear_stands_before_it_bites_and_comes_down() {
    let mut mind = Mind::new(POLAR_BEAR, 7, &Foods::default());
    let angry = |x: f64| MobSenses {
        target: Some([x, 63.0, 0.5].into()),
        ..alone()
    };
    // It comes from afar: one whose target is in reach from the start bites at once.
    let actions: Vec<MobAction> = (0..50)
        .map(|t| tick(&mut mind, &angry(if t < 5 { 12.5 } else { 1.5 })))
        .collect();
    let stands = |on: bool| MobLooks::default().flag("standing", on);
    let up = actions.iter().position(|a| a.looks == stands(true));
    let bite = actions.iter().position(|a| a.attack.is_some());
    assert!(up.is_some() && up < bite, "{up:?} {bite:?}");
    let after = &actions[bite.unwrap_or_default()..];
    assert!(after.iter().any(|a| a.looks == stands(false)));
}

#[test]
fn a_bear_looks_for_those_that_it_sees_and_not_through_a_wall() {
    let players = near_player(6.5);
    let bear = MobSense {
        kind: "polar_bear".into(),
        size: [1.4, 1.4, 1.2],
        feet: [0.5, 63.0, 0.5].into(),
        ..MobSense::default()
    };
    for (walled, sees) in [(true, 0), (false, 1)] {
        let mut batch = MobBatch {
            players: players.to_vec(),
            mobs: vec![bear.clone()],
            ..MobBatch::default()
        };
        let mut sights = Sights::default();
        for _ in 0..10 {
            sights.tell(0, &mut batch, Kind::of, |rays| {
                Some(
                    rays.iter()
                        .map(|ray| walled.then(|| wall(ray.to)))
                        .collect(),
                )
            });
        }
        assert_eq!(batch.mobs[0].near.len(), sees);
    }
}

/// A hit on a block of a wall.
fn wall(point: Vec3) -> RayHit {
    RayHit::Block(BlockHit {
        pos: [3, 64, 0].into(),
        face: Side::West,
        point,
        state: 1,
    })
}
