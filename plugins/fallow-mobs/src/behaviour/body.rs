//! What the goals of one mob see and ask for.

use alloc::vec::Vec;
use orewyn::chunks::{BlockPos, Vec3};

use super::block_of;
use orewyn::chunks::mobs::{Graze, MobForage, MobHive, MobPeer, MobPlayer};
use orewyn::chunks::ticks::TickRandom;

use super::Wanted;
use super::wild::Woods;

/// How far any goal sees players and peers.
pub(super) const SEEN: f64 = 16.0;

/// The middle of the block `at`.
#[must_use]
pub fn block_centre(at: BlockPos) -> Vec3 {
    Vec3::new(
        f64::from(at.x) + 0.5,
        f64::from(at.y) + 0.5,
        f64::from(at.z) + 0.5,
    )
}

/// Whether `off` is at most `side` blocks east and south, and `height` up or down.
pub(super) fn within_box(off: Vec3, side: f64, height: f64) -> bool {
    off.x.abs() <= side && off.y.abs() <= height && off.z.abs() <= side
}

/// The square of the distance between `a` and `b`.
pub(crate) fn distance_sq(a: Vec3, b: Vec3) -> f64 {
    let off = a - b;
    off.x * off.x + off.y * off.y + off.z * off.z
}

/// What the goals of one mob see and ask for.
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts, not a state"
)]
pub(super) struct Body {
    pub(super) feet: Vec3,
    pub(super) eye_y: f64,
    /// The players near it in this tick.
    pub(super) players: Vec<MobPlayer>,
    pub(super) random: TickRandom,
    /// Whether it still walks a path.
    pub(super) walking: bool,
    pub(super) wanted: Option<Wanted>,
    /// What it looks at.
    pub(super) look: Option<Vec3>,
    pub(super) baby: bool,
    pub(super) in_love: bool,
    /// It was hurt a moment ago.
    pub(super) hurt: bool,
    /// The others of its kind near it, when it is in love or a baby.
    pub(super) peers: Vec<MobPeer>,
    /// The peer that it has a baby with in this tick.
    pub(super) mate: Option<u128>,
    /// It was told to sit.
    pub(super) sitting: bool,
    /// It has an owner, or trusts players.
    pub(super) tamed: bool,
    /// The feet of its owner, when it can follow them.
    pub(super) owner: Option<Vec3>,
    /// The feet of whom it is angry at.
    pub(super) target: Option<Vec3>,
    /// It sees whom it goes for.
    pub(super) sees_target: bool,
    /// Its fuse runs.
    pub(super) swelling: bool,
    /// Something lit its fuse for good.
    pub(super) ignited: bool,
    /// The feet of the mobs that it runs from.
    pub(super) feared: Vec<Vec3>,
    /// It runs after its target and bites what it reaches.
    pub(super) attacking: bool,
    /// There is grass to eat where it stands.
    pub(super) grazeable: bool,
    /// The step of eating that it takes in this tick.
    pub(super) graze: Option<Graze>,
    /// It dug up what it looked for in this tick.
    pub(super) found: bool,
    /// What it knows of flowers and hives, when it lives in one.
    pub(super) hive: HiveLife,
    /// What one that hunts and forages knows.
    pub(super) woods: Woods,
}

/// What a mob that lives in a hive remembers between its looks around.
#[derive(Debug, Default)]
pub(super) struct HiveLife {
    pub(super) nectar: bool,
    /// It is night or it rains.
    pub(super) homeward: bool,
    pub(super) flower: Option<BlockPos>,
    pub(super) home: Option<MobHive>,
    /// The ticks since it last had nectar.
    pub(super) without_nectar: u32,
    /// The hive that it goes into in this tick.
    pub(super) enter: Option<BlockPos>,
    /// It gathered nectar in this tick.
    pub(super) gathered: bool,
}

impl Body {
    /// A mob that has seen and wants nothing yet.
    pub(super) fn new(random: TickRandom) -> Self {
        Self {
            feet: [0.0; 3].into(),
            eye_y: 0.0,
            players: Vec::new(),
            random,
            walking: false,
            wanted: None,
            look: None,
            baby: false,
            in_love: false,
            hurt: false,
            peers: Vec::new(),
            mate: None,
            sitting: false,
            tamed: false,
            owner: None,
            target: None,
            sees_target: false,
            swelling: false,
            ignited: false,
            feared: Vec::new(),
            attacking: false,
            grazeable: false,
            graze: None,
            found: false,
            hive: HiveLife::default(),
            woods: Woods::default(),
        }
    }

    /// Takes in what a mob that has a home senses.
    pub(super) fn remember(&mut self, forage: Option<MobForage>) {
        let Some(forage) = forage else {
            return;
        };
        let hive = &mut self.hive;
        (hive.nectar, hive.homeward) = (forage.nectar, forage.homeward);
        hive.without_nectar = if forage.nectar {
            0
        } else {
            hive.without_nectar.saturating_add(1)
        };
        (hive.enter, hive.gathered) = (None, false);
        if let Some(found) = forage.found {
            (hive.flower, hive.home) = (found.flower, found.hive);
        }
    }

    /// Takes where its feet are and the players near them.
    pub(super) fn see(&mut self, feet: Vec3, players: &[MobPlayer]) {
        self.feet = feet;
        self.players.clear();
        let near = players
            .iter()
            .filter(|p| distance_sq(feet, p.feet) <= SEEN * SEEN);
        self.players.extend(near.cloned());
    }

    /// A random block at most `side` blocks from its own, and `height` up or down.
    pub(super) fn block_near(&mut self, [side, height]: [i32; 2]) -> BlockPos {
        let BlockPos { x, y, z } = block_of(self.feet);
        let mut near = |r: i32| self.random.next_between(-r, r);
        [x + near(side), y + near(height), z + near(side)].into()
    }

    /// Asks to walk at `speed` to one of a few random blocks that [`block_near`](Self::block_near)
    /// gives for `range`.
    pub(super) fn walk_near(&mut self, range: [i32; 2], speed: f32) {
        const TRIES: usize = 10;
        let targets = (0..TRIES).map(|_| self.block_near(range)).collect();
        self.wanted = Some(Wanted::Stroll(targets, speed));
        self.walking = true;
    }

    /// The square of the distance from its feet to `to`.
    pub(super) fn distance_sq(&self, to: Vec3) -> f64 {
        distance_sq(self.feet, to)
    }

    /// The nearest player within `range` blocks that `wanted` accepts.
    pub(super) fn nearest(
        &self,
        range: f64,
        wanted: impl Fn(&MobPlayer) -> bool,
    ) -> Option<&MobPlayer> {
        self.players
            .iter()
            .filter(|p| self.distance_sq(p.feet) <= range * range && wanted(p))
            .min_by(|a, b| {
                self.distance_sq(a.feet)
                    .total_cmp(&self.distance_sq(b.feet))
            })
    }

    /// The nearest peer that `wanted` accepts.
    pub(super) fn nearest_peer(&self, wanted: impl Fn(&MobPeer) -> bool) -> Option<&MobPeer> {
        self.peers.iter().filter(|p| wanted(p)).min_by(|a, b| {
            self.distance_sq(a.feet)
                .total_cmp(&self.distance_sq(b.feet))
        })
    }

    pub(super) fn peer(&self, id: u128) -> Option<&MobPeer> {
        self.peers.iter().find(|p| p.id == id)
    }

    pub(super) fn player(&self, id: u128) -> Option<&MobPlayer> {
        self.players.iter().find(|p| p.id == id)
    }

    /// Whether an event of the chance of 1 in `one_in` happens.
    pub(super) fn chance(&mut self, one_in: u32) -> bool {
        self.random.next_below(one_in) == 0
    }
}
