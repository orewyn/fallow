//! One that keeps watch: it goes for its foes and for whoever hurts it, and it hits them with a
//! fling or throws snowballs at them. It walks and looks as an animal that never panics.
//!
//! `ponytail:` it strolls anywhere, with no pull back to a village, and its foes are the mobs
//! among the 8 of other types nearest to it. Upgrade path: the villagers as a goal, and more
//! mobs in `near` from orewyn.

use crate::foods::Foods;
use alloc::boxed::Box;
use alloc::vec::Vec;
use orewyn::chunks::Rotation;
use orewyn::chunks::Vec3;

use orewyn::chunks::mobs::{
    MobAction, MobAttack, MobHit, MobMind, MobProjectile, MobSenses, MobShot, MobTarget, MobWorld,
};
use orewyn::chunks::ticks::TickRandom;

use super::body::distance_sq;
use super::sight::sees;
use super::{Animal, Mind};

/// The shortest and the longest anger, in ticks: 20 and 39 seconds.
const ANGER: [i32; 2] = [400, 780];
/// The speed and the inaccuracy of a thrown snowball.
const SHOT: [f32; 2] = [1.6, 12.0];
/// How far above the feet of a target a throw aims, and by how much more for each block of
/// distance, which makes up for the fall.
const AIM: [f64; 2] = [0.52, 0.2];
/// Between these distances from its target one that flings steps straight at it.
const CLOSE: f64 = 1.2;
const NEAR: f64 = 3.0;

/// What differs between the sentries.
#[derive(Debug, Clone, Copy)]
pub struct Sentry {
    /// Its numbers as a walking mob. Its `fights` gives the speed at which it runs at a foe.
    pub body: Animal,
    /// The types that it goes for on sight, without `minecraft:`.
    pub foes: &'static [&'static str],
    /// The blocks within which it sees a foe.
    pub range: f64,
    /// How it attacks.
    pub strikes: Strikes,
    /// The items that a player can use on it.
    pub clicks: &'static [&'static str],
}

/// How a sentry attacks.
#[derive(Debug, Clone, Copy)]
pub enum Strikes {
    /// It hits what it reaches, for a damage between these.
    Fling {
        /// The least and the most damage.
        damage: [f32; 2],
    },
    /// It throws snowballs.
    Throw {
        /// The blocks from which it throws and stops walking.
        within: f64,
        /// The ticks between two throws.
        every: u32,
    },
}

/// Who it is angry at, and the foe that it saw.
#[derive(Debug, Default)]
struct Watch {
    /// Who hurt it, and the ticks left.
    grudge: Option<(u128, u32)>,
    hit_by: Option<u128>,
    hurt: bool,
    foe: Option<u128>,
}

/// The mind of one sentry.
#[derive(Debug)]
pub struct SentryMind {
    walks: Box<Mind>,
    sentry: Sentry,
    watch: Watch,
    random: TickRandom,
    wait: u32,
}

/// Where the feet of the player or the mob `id` are.
fn feet_of(senses: &MobSenses<'_>, id: u128) -> Option<Vec3> {
    let player = senses.players.iter().find(|p| p.id == id && !p.harmless);
    player.map(|p| p.feet).or_else(|| {
        let mob = senses.near.iter().find(|m| m.id == id);
        mob.map(|m| m.feet)
    })
}

impl Watch {
    /// One tick: whom it goes for.
    fn tick(
        &mut self,
        senses: &MobSenses<'_>,
        sentry: &Sentry,
        world: &dyn MobWorld,
        random: &mut TickRandom,
    ) -> Option<u128> {
        let new = senses.hurt_by != self.hit_by || (senses.hurt && !self.hurt);
        (self.hit_by, self.hurt) = (senses.hurt_by, senses.hurt);
        if let Some(by) = senses.hurt_by.filter(|_| new) {
            let [least, most] = ANGER;
            self.grudge = Some((by, random.next_between(least, most).unsigned_abs()));
        }
        self.grudge = self.grudge.and_then(|(id, left)| {
            feet_of(senses, id)?;
            Some((id, left.checked_sub(1)?))
        });
        if let Some((id, _)) = self.grudge {
            return Some(id);
        }
        let near = |m: &Vec3| distance_sq(senses.feet, *m) <= sentry.range * sentry.range;
        let is_foe = |kind: &str| sentry.foes.contains(&kind);
        let kept = self.foe.filter(|&id| {
            let mut mobs = senses.near.iter();
            mobs.any(|m| m.id == id && near(&m.feet))
        });
        let Vec3 { x, y, z } = senses.feet;
        let eyes = [x, y + f64::from(senses.size[2]), z];
        self.foe = kept.or_else(|| {
            // `near` has the nearest first.
            let seen = senses.near.iter().find(|m| {
                let at = [m.feet.x, m.feet.y + 1.0, m.feet.z];
                is_foe(&m.kind) && near(&m.feet) && sees(world, eyes.into(), at.into())
            });
            seen.map(|m| m.id)
        });
        self.foe
    }
}

impl SentryMind {
    /// The mind of a new `sentry`.
    #[must_use]
    pub fn new(sentry: Sentry, seed: u64) -> Self {
        Self {
            walks: Box::new(Mind::new(sentry.body, seed, &Foods::default())),
            sentry,
            watch: Watch::default(),
            random: TickRandom::new(&[seed, 1]),
            wait: 0,
        }
    }

    /// Makes `action` attack the target at `at` as the sentry does.
    fn strike(&mut self, senses_feet: Vec3, sees: bool, at: Vec3, action: &mut MobAction) {
        match self.sentry.strikes {
            Strikes::Fling {
                damage: [least, most],
            } => {
                self.close_in(senses_feet, at, action);
                if action.attack.is_some() {
                    let part = self.random.next_below(1_000);
                    #[expect(clippy::cast_precision_loss, reason = "below 1,000")]
                    let damage = least + (most - least) * (part as f32 / 1_000.0);
                    action.attack = Some(MobAttack::Hit(MobHit {
                        damage,
                        effects: Vec::new(),
                    }));
                }
            }
            Strikes::Throw { within, every } => {
                action.attack = None;
                if !sees || distance_sq(senses_feet, at) > within * within {
                    return;
                }
                (action.drive.ahead, action.drive.side) = (0.0, 0.0);
                if self.wait > 0 {
                    return;
                }
                self.wait = every;
                let far = libm::hypot(at.x - senses_feet.x, at.z - senses_feet.z);
                let [speed, spread] = SHOT;
                action.attack = Some(MobAttack::Shoot(MobShot {
                    projectile: MobProjectile::Snowball,
                    at: [at.x, at.y + AIM[0] + AIM[1] * far, at.z].into(),
                    speed,
                    spread,
                    damage: 0.0,
                    effects: Vec::new(),
                }));
            }
        }
    }
}

impl SentryMind {
    /// Steps straight at a target that is near. The path of a wide mob ends short of its reach.
    fn close_in(&self, feet: Vec3, at: Vec3, action: &mut MobAction) {
        let Vec3 {
            x: dx,
            y: dy,
            z: dz,
        } = at - feet;
        let far = libm::hypot(dx, dz);
        if !(CLOSE..NEAR).contains(&far) || libm::fabs(dy) > 1.0 {
            return;
        }
        #[expect(clippy::cast_possible_truncation, reason = "degrees")]
        let yaw = libm::atan2(dz, dx).to_degrees() as f32 - 90.0;
        let speed = self.sentry.body.speed * self.sentry.body.fights.map_or(1.0, |f| f.chase);
        (action.yaw, action.head) = (yaw, Rotation::new(yaw, 0.0));
        (action.drive.ahead, action.drive.side) = (speed, 0.0);
        action.drive.speed = speed;
    }
}

impl MobMind for SentryMind {
    fn tick(&mut self, senses: MobSenses<'_>, world: &mut dyn MobWorld) -> MobAction {
        self.wait = self.wait.saturating_sub(1);
        let target = self
            .watch
            .tick(&senses, &self.sentry, world, &mut self.random);
        let at = target.and_then(|id| feet_of(&senses, id));
        let (feet, sees_target, had) = (senses.feet, senses.sees_target, senses.target);
        // It never panics.
        let calm = MobSenses {
            hurt: false,
            attacked: false,
            hurt_by: None,
            ..senses
        };
        let mut action = self.walks.tick(calm, world);
        action.target = match target {
            Some(id) => MobTarget::Entity(id),
            None if had.is_some() => MobTarget::Nobody,
            None => MobTarget::Keep,
        };
        match at {
            Some(at) => self.strike(feet, sees_target, at, &mut action),
            None => action.attack = None,
        }
        action
    }
}
