//! A flier that rests upside down under a block, as the bat of vanilla 26.4.1: it wakes when a
//! player comes near, when it is hurt or when its block goes, flutters to spots near it without a
//! path, and now and then hangs again from a block that it meets.
//!
//! `ponytail:` it flies by the input of its drive, so it speeds up more slowly than vanilla's and
//! reaches about two thirds of the speed. Upgrade path: a velocity of `MobAction`, as jets have.
//! It takes off without a sound. Upgrade path: the level event 1025 from a mind.

use orewyn::chunks::mobs::{MobAction, MobLooks, MobMind, MobSenses, MobWorld};
use orewyn::chunks::physics::Drive;
use orewyn::chunks::ticks::TickRandom;
use orewyn::mobs::block_of;

/// A player this near wakes it.
const WAKES: f64 = 4.0;
/// One chance in this many ticks of another spot, and of hanging from a block above.
const TURNS: u32 = 30;
const HANGS: u32 = 100;
/// A spot this near is reached.
const REACHED: f64 = 2.0;
/// The walking speed, which counts only as it takes off from a floor.
const SPEED: f32 = 0.1;
/// How hard it climbs and sinks, against 1 ahead.
const CLIMB: f32 = 0.7;

/// The mind of one flier that rests under blocks.
#[derive(Debug)]
pub struct FlitMind {
    random: TickRandom,
    /// Where it hangs; `None` while it flies.
    hangs: Option<[f64; 3]>,
    /// The block that it flies to.
    spot: Option<[i32; 3]>,
    /// Whether clients were told how it looks.
    shown: Option<bool>,
}

/// Where the feet of a mob of `height` hang in the block of `feet`, under the block above.
fn under(feet: [f64; 3], height: f32) -> Option<([f64; 3], [i32; 3])> {
    let [x, y, z] = block_of(feet);
    let at = [feet[0], f64::from(y + 1) - f64::from(height), feet[2]];
    Some((at, [x, y.checked_add(1)?, z]))
}

fn far(from: [f64; 3], to: [f64; 3]) -> f64 {
    libm::sqrt((0..3).map(|i| (to[i] - from[i]) * (to[i] - from[i])).sum())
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
    fn rests(senses: &MobSenses<'_>, world: &dyn MobWorld, above: [i32; 3]) -> bool {
        let near = |p: [f64; 3]| far(senses.feet, p) <= WAKES;
        !senses.hurt && world.solid(above) && !senses.players.iter().any(|p| near(p.feet))
    }

    /// The yaw and the drive towards its spot, which it first chooses anew if it must.
    fn fly(&mut self, feet: [f64; 3], world: &dyn MobWorld) -> (f32, Drive) {
        let middle =
            |[x, y, z]: [i32; 3]| [f64::from(x) + 0.5, f64::from(y) + 0.1, f64::from(z) + 0.5];
        let kept = self.spot.filter(|&spot| {
            !world.solid(spot)
                && !world.water(spot)
                && far(feet, middle(spot)) >= REACHED
                && self.random.next_below(TURNS) != 0
        });
        let spot = kept.unwrap_or_else(|| {
            let [x, y, z] = block_of(feet);
            let mut off = |r: i32| self.random.next_between(0, r) - self.random.next_between(0, r);
            let (dx, dz) = (off(6), off(6));
            [x + dx, y + self.random.next_between(-2, 3), z + dz]
        });
        self.spot = Some(spot);
        let [dx, dy, dz] = core::array::from_fn(|i| middle(spot)[i] - feet[i]);
        #[expect(clippy::cast_possible_truncation, reason = "degrees")]
        let yaw = -(libm::atan2(dx, dz).to_degrees()) as f32;
        let climb = if dy > 0.0 { CLIMB } else { -CLIMB };
        let drive = Drive {
            ahead: 1.0,
            speed: SPEED,
            flight: Some(climb),
            ..Drive::HOVER
        };
        (yaw, drive)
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
            self.hangs = None;
            let (yaw, drive) = self.fly(senses.feet, world);
            (action.yaw, action.head, action.drive) = (yaw, [yaw, 0.0], drive);
        }
        let resting = self.hangs.is_some();
        if self.shown != Some(resting) {
            self.shown = Some(resting);
            action.looks = MobLooks::default().flag("resting", resting);
        }
        action
    }
}
