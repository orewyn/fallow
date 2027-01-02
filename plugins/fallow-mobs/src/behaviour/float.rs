//! A monster that floats, as the ghast of vanilla 26.4.1: it drifts to places near it without a
//! path, faces the player that it goes for and shoots at them from afar.
//!
//! `ponytail:` it looks whether a place is free at a few points of its box, where vanilla sweeps
//! the whole box, and it shoots from the middle of its body, where vanilla starts the shot 4
//! blocks ahead. Upgrade path: a sweep of a box in `MobWorld`, and a start for a shot in the
//! contract.

use alloc::vec::Vec;

use orewyn::chunks::mobs::Jet;
use orewyn::chunks::mobs::{
    MobAction, MobAttack, MobLooks, MobMind, MobPlayer, MobProjectile, MobSenses, MobShot,
    MobTarget, MobWorld, Monster,
};
use orewyn::chunks::physics::Drive;
use orewyn::chunks::ticks::TickRandom;
use orewyn::chunks::{Rotation, Vec3};

use super::block_of;
use super::body::distance_sq;
use super::sight::{MEMORY, sees};

/// How far to each side of it the next place may be.
const DRIFT: f64 = 16.0;
/// A place nearer than this is reached, and one farther than this is given up.
const NEAR: f64 = 1.0;
const FAR: f64 = 60.0;
/// The shortest wait between two pushes, and how much longer it may be.
const PUSH_WAIT: u32 = 2;
const PUSH_SPREAD: u32 = 5;
/// What one push adds to its speed.
const PUSH: f64 = 0.1;
/// One look around in this many ticks finds a player.
const LOOKS: u32 = 10;
/// The height of the middle of a player over their feet.
const MIDDLE: f64 = 0.9;

/// What differs between the monsters that float.
#[derive(Debug, Clone, Copy)]
pub struct Floater {
    /// Its `max_health`.
    pub health: f32,
    /// What the instance keeps of it.
    pub monster: Monster,
    /// What it shoots.
    pub shoots: MobProjectile,
    /// How fast a shot starts, in blocks a tick.
    pub speed: f32,
    /// The blocks within which it shoots at a player that it sees.
    pub range: f64,
    /// It first goes for a player at most this far above or below it.
    pub level: f64,
    /// The ticks of sight before it warns, and before it shoots.
    pub charge: [i32; 2],
    /// The ticks that it rests after a shot.
    pub rest: i32,
    /// The level event of its warning.
    pub warns: i32,
    /// What its own shot does to it when a player hits it back.
    pub turned_back: f32,
}

/// The mind of one floating monster.
#[derive(Debug)]
pub struct FloatMind {
    floater: Floater,
    random: TickRandom,
    /// The place that it drifts to.
    spot: Option<Vec3>,
    /// The ticks until it pushes again.
    wait: u32,
    /// The player it goes for, and the ticks that it has not seen them.
    target: Option<(u128, u32)>,
    charge: i32,
    /// Whether clients were told that it charges.
    shown: bool,
}

fn yaw_to(way: Vec3) -> f32 {
    #[expect(clippy::cast_possible_truncation, reason = "degrees")]
    let yaw = -(libm::atan2(way.x, way.z).to_degrees()) as f32;
    yaw
}

impl FloatMind {
    /// The mind of a new `floater`.
    #[must_use]
    pub fn new(floater: Floater, seed: u64) -> Self {
        Self {
            floater,
            random: TickRandom::new(&[seed]),
            spot: None,
            wait: 0,
            target: None,
            charge: 0,
            shown: false,
        }
    }

    /// The player that it goes for, and whether it sees them now.
    fn watch<'a>(
        &mut self,
        senses: &MobSenses<'a>,
        world: &dyn MobWorld,
    ) -> Option<(&'a MobPlayer, bool)> {
        let Vec3 { x, y, z } = senses.feet;
        let eyes: Vec3 = [x, y + f64::from(senses.size[2]), z].into();
        let seen = |p: &MobPlayer| sees(world, eyes, [p.feet.x, p.eye_y, p.feet.z].into());
        let far = self.floater.monster.follow_range;
        let reaches = |p: &&MobPlayer| !p.harmless && distance_sq(senses.feet, p.feet) <= far * far;
        let kept = self.target.and_then(|(id, unseen)| {
            let player = senses.players.iter().find(|p| p.id == id).filter(reaches)?;
            let sight = seen(player);
            let unseen = if sight { 0 } else { unseen + 1 };
            (unseen <= MEMORY).then_some((player, unseen, sight))
        });
        let found = kept.or_else(|| {
            if self.random.next_below(LOOKS) != 0 {
                return None;
            }
            let level = |p: &&MobPlayer| libm::fabs(p.feet.y - y) <= self.floater.level;
            let near = senses.players.iter().filter(reaches).filter(level);
            let player = near.filter(|p| seen(p)).min_by(|a, b| {
                distance_sq(senses.feet, a.feet).total_cmp(&distance_sq(senses.feet, b.feet))
            })?;
            Some((player, 0, true))
        });
        self.target = found.map(|(p, unseen, _)| (p.id, unseen));
        found.map(|(p, _, sight)| (p, sight))
    }

    /// Whether the way to `spot` is free for a body of `size`.
    fn free(feet: Vec3, size: [f32; 3], spot: Vec3, world: &dyn MobWorld) -> bool {
        let [width, height, _] = size.map(f64::from);
        let half = width / 2.0 - 0.01;
        let way = spot - feet;
        let far = libm::sqrt(distance_sq(feet, spot));
        let mut steps = 1.0;
        while steps < far {
            let part = steps / far;
            let at = Vec3::new(
                feet.x + way.x * part,
                feet.y + way.y * part,
                feet.z + way.z * part,
            );
            let blocked = [-half, 0.0, half].into_iter().any(|dx| {
                [-half, 0.0, half].into_iter().any(|dz| {
                    [0.0, height / 2.0, height - 0.01]
                        .into_iter()
                        .any(|dy| world.solid(block_of([at.x + dx, at.y + dy, at.z + dz])))
                })
            });
            if blocked {
                return false;
            }
            steps += 2.0;
        }
        true
    }

    /// The velocity of a push towards its place, which it first chooses anew if it must.
    fn drift(&mut self, senses: &MobSenses<'_>, world: &dyn MobWorld) -> Option<Vec3> {
        let feet = senses.feet;
        let kept = self
            .spot
            .filter(|&spot| (NEAR * NEAR..=FAR * FAR).contains(&distance_sq(feet, spot)));
        let spot = kept.unwrap_or_else(|| {
            let mut off = || (f64::from(self.random.next_below(2_001)) / 1_000.0 - 1.0) * DRIFT;
            Vec3::new(feet.x + off(), feet.y + off(), feet.z + off())
        });
        self.spot = Some(spot);
        if self.wait > 0 {
            self.wait -= 1;
            return None;
        }
        self.wait = PUSH_WAIT + self.random.next_below(PUSH_SPREAD);
        if !Self::free(feet, senses.size, spot, world) {
            self.spot = None;
            return None;
        }
        let far = libm::sqrt(distance_sq(feet, spot));
        let Vec3 { x, y, z } = senses.velocity;
        let way = spot - feet;
        Some(Vec3::new(
            x + way.x / far * PUSH,
            y + way.y / far * PUSH,
            z + way.z / far * PUSH,
        ))
    }

    /// One tick of the charge at `player`: the warning and the shot.
    fn aim(&mut self, feet: Vec3, player: Option<(&MobPlayer, bool)>, action: &mut MobAction) {
        let range = self.floater.range * self.floater.range;
        let Some((player, _)) =
            player.filter(|&(p, sight)| sight && distance_sq(feet, p.feet) <= range)
        else {
            self.charge -= i32::from(self.charge > 0);
            return;
        };
        self.charge += 1;
        let [warns_at, shoots_at] = self.floater.charge;
        if self.charge == warns_at {
            action.level_event = Some(self.floater.warns);
        }
        if self.charge == shoots_at {
            self.charge = -self.floater.rest;
            action.attack = Some(MobAttack::Shoot(MobShot {
                projectile: self.floater.shoots,
                at: [player.feet.x, player.feet.y + MIDDLE, player.feet.z].into(),
                speed: self.floater.speed,
                spread: 0.0,
                damage: 0.0,
                effects: Vec::new(),
            }));
        }
    }
}

impl MobMind for FloatMind {
    fn tick(&mut self, senses: MobSenses<'_>, world: &mut dyn MobWorld) -> MobAction {
        let had = senses.target;
        let player = self.watch(&senses, world);
        let mut action = MobAction::facing(senses.yaw);
        action.drive = Drive::HOVER;
        action.jet = self.drift(&senses, world).map(Jet::Push);
        let way = player.map_or(senses.velocity, |(p, _)| p.feet - senses.feet);
        if libm::fabs(way.x) + libm::fabs(way.z) > 1.0e-3 {
            let yaw = yaw_to(way);
            (action.yaw, action.head) = (yaw, Rotation::new(yaw, 0.0));
        }
        action.target = match player {
            Some((p, _)) => MobTarget::Entity(p.id),
            None if had.is_some() => MobTarget::Nobody,
            None => MobTarget::Keep,
        };
        self.aim(senses.feet, player, &mut action);
        let charging = self.charge > self.floater.charge[0];
        if self.shown != charging {
            self.shown = charging;
            action.looks = MobLooks::default().flag("charged", charging);
        }
        action
    }
}
