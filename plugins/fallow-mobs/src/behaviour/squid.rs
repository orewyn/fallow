//! A squid, as in vanilla 26.4.1: its tentacles beat, each stroke pushes it the way it wants and it
//! glides until the next. Hurt in water, it swims from the player who did it.
//!
//! `ponytail:` it rests only when no player is near enough to run it, not after 100 ticks without
//! an action. Upgrade path: the no action time of spawned mobs.

use core::f32::consts::{PI, TAU};
use orewyn::chunks::Vec3;

use super::block_of;
use orewyn::chunks::mobs::{Jet, MobAction, MobMind, MobSenses, MobWorld};
use orewyn::chunks::ticks::TickRandom;

use super::look::wrap;

/// One chance in this many ticks of a new way.
const TURNS: u32 = 50;
/// How near the attacker must be, and the speed, which falls off from this far away.
const FEARS: f64 = 10.0;
const FLEE: f64 = 3.0;
const EASES: f64 = 5.0;

/// The mind of one squid.
#[derive(Debug)]
pub struct SquidMind {
    random: TickRandom,
    /// Where the tentacles are in their stroke, of a turn, and how fast they beat.
    beat: f32,
    pace: f32,
    /// The velocity of the next strokes.
    way: Vec3,
}

impl SquidMind {
    /// The mind of a new squid.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut random = TickRandom::new(&[seed]);
        let pace = pace(&mut random);
        Self {
            random,
            beat: 0.0,
            pace,
            way: Vec3::default(),
        }
    }

    /// Chooses the velocity of its strokes.
    fn choose(&mut self, senses: &MobSenses<'_>, world: &dyn MobWorld, swims: bool) {
        let rests = length_sq(self.way) <= 1.0e-5;
        if !swims || rests || self.random.next_below(TURNS) == 0 {
            let turn = unit(&mut self.random) * TAU;
            let rise = unit(&mut self.random) * 0.2 - 0.1;
            let (x, z) = (libm::cosf(turn) * 0.2, libm::sinf(turn) * 0.2);
            self.way = Vec3::new(x.into(), rise.into(), z.into());
        }
        if let Some(from) = senses.threat.filter(|_| swims) {
            self.flee(senses.feet, from, world);
        }
    }

    fn flee(&mut self, feet: Vec3, from: Vec3, world: &dyn MobWorld) {
        let off = feet - from;
        let far = libm::sqrt(length_sq(off));
        let at = block_of(feet + off);
        let water = world.water(at);
        if far >= FEARS || (!water && world.solid(at)) {
            return;
        }
        let speed = FLEE - (far - EASES).max(0.0) / EASES;
        let step = |v: f64| v * speed / 20.0;
        let mut way = Vec3::new(step(off.x), step(off.y), step(off.z));
        if !water {
            way.y -= step(off.y);
        }
        self.way = way;
    }

    /// Beats the tentacles on by a tick. Out of water they only beat.
    fn beat(&mut self, swims: bool) -> Option<Jet> {
        self.beat += self.pace;
        if self.beat > TAU {
            self.beat -= TAU;
            if self.random.next_below(10) == 0 {
                self.pace = pace(&mut self.random);
            }
            return Some(Jet::Starts);
        }
        let jet = if self.beat >= PI {
            Some(Jet::Glide)
        } else {
            (self.beat > PI * 0.75).then_some(Jet::Push(self.way))
        };
        jet.filter(|_| swims)
    }
}

fn length_sq(of: Vec3) -> f64 {
    of.x * of.x + of.y * of.y + of.z * of.z
}

/// From 0 up to 1.
fn unit(random: &mut TickRandom) -> f32 {
    f32::from(u16::try_from(random.next_below(1000)).unwrap_or_default()) / 1000.0
}

/// How far a new squid's tentacles go each tick.
fn pace(random: &mut TickRandom) -> f32 {
    0.2 / (unit(random) + 1.0)
}

/// Turns the body a tenth of the way to where it swims.
fn face(yaw: f32, way: Vec3) -> f32 {
    if libm::hypot(way.x, way.z) < 1.0e-5 {
        return yaw;
    }
    #[expect(clippy::cast_possible_truncation, reason = "degrees")]
    let wanted = -(libm::atan2(way.x, way.z).to_degrees()) as f32;
    let off = wrap(wanted - yaw);
    yaw + off * 0.1
}

impl MobMind for SquidMind {
    fn tick(&mut self, senses: MobSenses<'_>, world: &mut dyn MobWorld) -> MobAction {
        let swims = world.water(block_of(senses.feet));
        self.choose(&senses, world, swims);
        let jet = self.beat(swims);
        let yaw = if swims {
            face(senses.yaw, self.way)
        } else {
            senses.yaw
        };
        MobAction {
            jet,
            ..MobAction::facing(yaw)
        }
    }
}
