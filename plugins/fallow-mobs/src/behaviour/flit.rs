//! A flier that rests upside down under a block, as the bat of vanilla 26.4.1: it wakes when a
//! player comes near, when it is hurt or when its block goes, flutters to spots near it without a
//! path, and now and then hangs again from a block that it meets.

use super::block_of;
use orewyn::chunks::Rotation;
use orewyn::chunks::mobs::{Jet, MobAction, MobLooks, MobMind, MobSenses, MobWorld};
use orewyn::chunks::physics::Drive;
use orewyn::chunks::ticks::TickRandom;
use orewyn::chunks::{BlockPos, Vec3};

use super::body::distance_sq;

/// A player this near wakes it.
const WAKES: f64 = 4.0;
/// One chance in this many ticks of another spot, and of hanging from a block above.
const TURNS: u32 = 30;
const HANGS: u32 = 100;
/// A spot this near is reached.
const REACHED: f64 = 2.0;
/// The walking speed, which counts only as it takes off from a floor.
const SPEED: f32 = 0.1;
/// The speed that it steers each axis towards: east, up and south.
const CRUISE: Vec3 = Vec3::new(0.5, 0.7, 0.5);
/// The part of the gap to that speed that it closes in a tick.
const STEERS: f64 = 0.1;
/// What it keeps of its climb or sink from one tick to the next.
const KEEPS: f64 = 0.6;
/// The input ahead.
const AHEAD: f32 = 0.5;
/// The level event of its takeoff.
const TAKEOFF: i32 = 1025;

/// The mind of one flier that rests under blocks.
#[derive(Debug)]
pub struct FlitMind {
    random: TickRandom,
    /// Where it hangs; `None` while it flies.
    hangs: Option<Vec3>,
    /// The block that it flies to.
    spot: Option<BlockPos>,
    /// Whether clients were told how it looks.
    shown: Option<bool>,
}

/// Where the feet of a mob of `height` hang in the block of `feet`, under the block above.
fn under(feet: Vec3, height: f32) -> Option<(Vec3, BlockPos)> {
    let BlockPos { x, y, z } = block_of(feet);
    let at = [feet.x, f64::from(y + 1) - f64::from(height), feet.z];
    Some((at.into(), [x, y.checked_add(1)?, z].into()))
}

fn far(from: Vec3, to: Vec3) -> f64 {
    libm::sqrt(distance_sq(from, to))
}

impl FlitMind {
    /// The mind of a new flier, which rests if a block is above it.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            random: TickRandom::new(&[seed]),
            hangs: None,
            spot: None,
            shown: None,
        }
    }

    /// Whether it goes on resting at `at` under the block `above`.
    fn rests(senses: &MobSenses<'_>, world: &dyn MobWorld, above: BlockPos) -> bool {
        let near = |p: Vec3| far(senses.feet, p) <= WAKES;
        !senses.hurt && world.solid(above) && !senses.players.iter().any(|p| near(p.feet))
    }

    /// The velocity of the next tick towards its spot, which it first chooses anew if it must.
    fn fly(&mut self, senses: &MobSenses<'_>, world: &dyn MobWorld) -> Vec3 {
        let feet = senses.feet;
        let middle = |BlockPos { x, y, z }: BlockPos| {
            Vec3::new(f64::from(x) + 0.5, f64::from(y) + 0.1, f64::from(z) + 0.5)
        };
        let kept = self.spot.filter(|&spot| {
            !world.solid(spot)
                && !world.water(spot)
                && far(feet, middle(spot)) >= REACHED
                && self.random.next_below(TURNS) != 0
        });
        let spot = kept.unwrap_or_else(|| {
            let BlockPos { x, y, z } = block_of(feet);
            let mut off = |r: i32| self.random.next_between(0, r) - self.random.next_between(0, r);
            let (dx, dz) = (off(6), off(6));
            [x + dx, y + self.random.next_between(-2, 3), z + dz].into()
        });
        self.spot = Some(spot);
        let Vec3 { x, y, z } = senses.velocity;
        let off = middle(spot) - feet;
        let steer = |was: f64, off: f64, cruise: f64| was + (off.signum() * cruise - was) * STEERS;
        Vec3::new(
            steer(x, off.x, CRUISE.x),
            steer(y * KEEPS, off.y, CRUISE.y),
            steer(z, off.z, CRUISE.z),
        )
    }
}

impl MobMind for FlitMind {
    fn tick(&mut self, senses: MobSenses<'_>, world: &mut dyn MobWorld) -> MobAction {
        let [_, height, _] = senses.size;
        let hang = under(senses.feet, height);
        // A new one starts to rest, so that it is found hanging after a restart too.
        let may_start = self.shown.is_none() || self.random.next_below(HANGS) == 0;
        let rests = hang.filter(|&(_, above)| {
            (self.hangs.is_some() || may_start) && Self::rests(&senses, world, above)
        });
        let mut action = MobAction::facing(senses.yaw);
        action.drive = Drive::HOVER;
        if let Some((at, _)) = rests {
            let at = *self.hangs.get_or_insert(at);
            // A teleport also stops it.
            if far(senses.feet, at) > 1.0e-3 {
                action.teleport = Some(at);
            }
            self.spot = None;
        } else {
            // A hurt one takes off without a sound, as in vanilla.
            let took_off = self.hangs.take().is_some() && !senses.hurt;
            action.level_event = took_off.then_some(TAKEOFF);
            let velocity = self.fly(&senses, world);
            #[expect(clippy::cast_possible_truncation, reason = "degrees")]
            let yaw = -(libm::atan2(velocity.x, velocity.z).to_degrees()) as f32;
            (action.yaw, action.head) = (yaw, Rotation::new(yaw, 0.0));
            action.jet = Some(Jet::Push(velocity));
            // Gravity pulls it, as vanilla's.
            action.drive = Drive {
                ahead: AHEAD,
                speed: SPEED,
                ..Drive::default()
            };
        }
        let resting = self.hangs.is_some();
        if self.shown != Some(resting) {
            self.shown = Some(resting);
            action.looks = MobLooks::default().flag("resting", resting);
        }
        action
    }
}
