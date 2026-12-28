//! A mob that guards its babies: whom it goes for, when it stands and what a baby does.

use crate::Foods;
use alloc::vec::Vec;

use orewyn::chunks::mobs::{
    MobAction, MobLooks, MobMind, MobNear, MobPeer, MobPlayer, MobSenses, MobTarget,
};

use super::{Floor, alone, holding};
use crate::animals::POLAR_BEAR;
use crate::behaviour::Mind;

fn near_player(x: f64) -> [MobPlayer; 1] {
    [holding("minecraft:stick", x)]
}

const CUB: MobPeer = MobPeer {
    id: 2,
    feet: [3.5, 63.0, 0.5],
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
    let guarding = MobSenses {
        peers: &[CUB],
        ..senses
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
    let fox = [MobNear {
        in_love: false,
        id: 9,
        kind: "fox".into(),
        feet: [5.5, 63.0, 0.5],
    }];
    let senses = MobSenses {
        near: &fox,
        ..alone()
    };
    let target = tick(&mut Mind::new(POLAR_BEAR, 7, &Foods::default()), &senses).target;
    assert_eq!(target, MobTarget::Entity(9));
}

#[test]
fn a_bear_stands_before_it_bites_and_comes_down() {
    let mut mind = Mind::new(POLAR_BEAR, 7, &Foods::default());
    let angry = |x: f64| MobSenses {
        target: Some([x, 63.0, 0.5]),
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
