//! A mind in a flat world that is drawn by hand: what it walks to and what it leaves alone.

use alloc::borrow::ToOwned;
use alloc::vec;
use alloc::vec::Vec;
use orewyn::chunks::BlockPos;

use orewyn::chunks::mobs::{MobAction, MobMind, MobPlayer, MobSenses, MobWorld};
use orewyn::chunks::paths::{FoundPath, PathQuery};

use super::{Animal, Mind};
use crate::Foods;

mod amphibian;
mod anger;
mod cats;
mod curl;
mod dig;
mod eggs;
mod family;
mod flit;
mod graze;
mod guard;
mod hare;
mod pets;
mod puff;
mod schools;
mod steed;
mod walking;

const ANIMAL: Animal = Animal {
    hostile: None,
    health: Some(10.0),
    fights: None,
    flight: None,
    hive: false,
    panic: 2.0,
    speed: 0.25,
    stroll: 1.0,
    tempt: 1.2,
    food: &["minecraft:wheat"],
    follow_parent: 1.25,
    feeds: &["minecraft:wheat"],
    lays: false,
    digs: false,
    egg: None,
    hare: None,
    guards: None,
    wild: None,
    tamed_by: None,
    shy: false,
    curls: false,
    grazes: false,
};

/// A floor at y = 62, under water where `flooded`.
#[derive(Default)]
struct Floor {
    flooded: bool,
    grassy: bool,
    asked: Vec<BlockPos>,
}

impl MobWorld for Floor {
    fn find_path(&mut self, query: &PathQuery) -> Option<FoundPath> {
        let target = query.targets[0];
        self.asked.push(target);
        Some(FoundPath {
            nodes: vec![target],
            target,
            reached: true,
            distance: 0.0,
            climb_to: None,
        })
    }

    fn solid(&self, BlockPos { y, .. }: BlockPos) -> bool {
        y < 63
    }

    fn water(&self, BlockPos { y, .. }: BlockPos) -> bool {
        self.flooded && y == 63
    }

    fn grazeable(&self, _: BlockPos) -> bool {
        self.grassy
    }

    fn wooden_door(&self, _: BlockPos) -> bool {
        false
    }
}

/// A grown animal at the middle of the floor, with no other.
fn alone() -> MobSenses<'static> {
    MobSenses {
        feet: [0.5, 63.0, 0.5].into(),
        yaw: 0.0,
        size: [0.9, 1.4, 1.3],
        on_ground: true,
        players: &[],
        id: 1,
        baby: false,
        in_love: false,
        peers: &[],
        sees_target: false,
        ignited: false,
        feared: &[],
        resting: false,
        note: None,
        jukebox: None,
        velocity: [0.0; 3].into(),
        leash: None,
        hurt: false,
        pushed: false,
        variant: None,
        color: None,
        parent_colors: None,
        sheared: false,
        attacked: false,
        curled: false,
        undead: &[],
        attributes: None,
        parents: None,
        sitting: false,
        tamed: false,
        owner: None,
        threat: None,
        target: None,
        forage: None,
        breaks_doors: false,
        near: &[],
        riders: &[],
        clicked: None,
        held: None,
        items: &[],
        hurt_by: None,
    }
}

/// The actions of 4,000 ticks of a mob that stays at the middle of the floor.
fn ticks(floor: &mut Floor, players: &[MobPlayer]) -> Vec<MobAction> {
    let mut mind = Mind::new(ANIMAL, 7, &Foods::default());
    (0..4_000)
        .map(|_| {
            let senses = MobSenses { players, ..alone() };
            mind.tick(senses, floor)
        })
        .collect()
}

fn holding(item: &str, x: f64) -> MobPlayer {
    MobPlayer {
        harmless: false,
        id: 1,
        feet: [x, 63.0, 0.5].into(),
        eye_y: 64.62,
        held: [None, Some(item.to_owned())],
        frightening: false,
    }
}

#[test]
fn it_strolls_to_blocks_that_it_can_stand_on() {
    let mut floor = Floor::default();

    let actions = ticks(&mut floor, &[]);

    assert!(!floor.asked.is_empty());
    assert!(
        floor.asked.iter().all(|&BlockPos { y, .. }| y == 63),
        "{:?}",
        floor.asked
    );
    assert!(actions.iter().any(|a| a.drive.ahead > 0.0));
}

#[test]
fn it_does_not_stroll_into_water() {
    let mut floor = Floor {
        flooded: true,
        ..Floor::default()
    };

    ticks(&mut floor, &[]);

    assert!(floor.asked.is_empty(), "{:?}", floor.asked);
}

#[test]
fn it_heads_for_food_in_the_off_hand_and_not_for_other_things() {
    let mut floor = Floor {
        flooded: true,
        ..Floor::default()
    };
    ticks(&mut floor, &[holding("minecraft:stick", 6.5)]);
    assert!(floor.asked.is_empty());

    ticks(&mut floor, &[holding("minecraft:wheat", 6.5)]);
    assert!(
        floor.asked.contains(&BlockPos::new(6, 63, 0)),
        "{:?}",
        floor.asked
    );
}

#[test]
fn it_does_not_follow_food_that_is_too_far() {
    let mut floor = Floor {
        flooded: true,
        ..Floor::default()
    };

    ticks(&mut floor, &[holding("minecraft:wheat", 11.5)]);

    assert!(floor.asked.is_empty(), "{:?}", floor.asked);
}
