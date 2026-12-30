//! A mob that carries: it walks where its errand sends it and strolls a little between errands.
//! The errand is the `target` of its senses, which [`Porters`](crate::Porters) sets before the
//! minds choose.

use super::block_of;
use super::body::within_box;
use orewyn::chunks::mobs::{MobAction, MobMind, MobSenses, MobWorld};
use orewyn::chunks::paths::{PathMode, PathQuery};
use orewyn::chunks::physics::Drive;
use orewyn::chunks::ticks::TickRandom;
use orewyn::chunks::{BlockPos, Vec3};
use orewyn::mobs::Walk;

use super::ground;

/// The `movement_speed` attribute.
const SPEED: f32 = 0.2;
/// How much faster it goes when it is hurt.
const PANIC: f32 = 1.5;
/// How long a path to an errand may be.
const FOLLOW_RANGE: f32 = 48.0;
/// The ticks between two paths.
const REPATH: u32 = 20;
/// One chance in this many ticks to stroll between errands.
const STROLL: u32 = 90;
/// The blocks to each side of a stroll.
const RADIUS: i32 = 2;

/// Whether a mob at `feet` can reach into the block whose bottom centre is `to`.
pub(crate) fn reaches(feet: Vec3, to: Vec3) -> bool {
    within_box(feet - to, 1.5, 1.5)
}

/// The mind of one that carries.
pub(crate) struct PorterMind {
    random: TickRandom,
    walk: Option<Walk>,
    /// Where the walk leads, and the ticks since it was found.
    leads: Option<(BlockPos, u32)>,
}

impl core::fmt::Debug for PorterMind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("PorterMind")
            .field("leads", &self.leads)
            .finish_non_exhaustive()
    }
}

impl PorterMind {
    pub(crate) fn new(seed: u64) -> Self {
        Self {
            random: TickRandom::new(&[seed]),
            walk: None,
            leads: None,
        }
    }

    /// A block within [`RADIUS`] that it can stand on.
    fn stroll(&mut self, feet: Vec3, world: &dyn MobWorld) -> Option<BlockPos> {
        let BlockPos { x, y, z } = block_of(feet);
        let mut side = || {
            let span = RADIUS.unsigned_abs() * 2 + 1;
            i32::try_from(self.random.next_below(span)).map_or(0, |n| n - RADIUS)
        };
        ground::standing(world, [x + side(), y, z + side()].into())
    }

    fn path(&mut self, senses: &MobSenses<'_>, world: &mut dyn MobWorld, to: BlockPos) {
        let [width, height, _] = senses.size;
        let mut query = PathQuery::new(0, PathMode::Walk, senses.feet, width, height, to);
        (query.follow_range, query.can_float) = (FOLLOW_RANGE, true);
        query.on_ground = senses.on_ground;
        self.walk = world.find_path(&query).map(|found| Walk::new(&found));
        self.leads = Some((to, 0));
    }

    /// Where to walk now, if a new path is due.
    fn plan(&mut self, senses: &MobSenses<'_>, world: &mut dyn MobWorld) {
        if !senses.on_ground {
            return;
        }
        let age = self.leads.map_or(REPATH, |(_, age)| age);
        if let Some(to) = senses.target.filter(|_| !senses.hurt) {
            // A path ends beside the block that it is for, so a chest itself is the goal.
            let to = block_of(to);
            if self.leads.is_none_or(|(at, _)| at != to) || (self.walk.is_none() && age >= REPATH) {
                self.path(senses, world, to);
            }
        } else if self.walk.is_none()
            && (senses.hurt || self.random.next_below(STROLL) == 0)
            && let Some(to) = self.stroll(senses.feet, world)
        {
            self.path(senses, world, to);
        }
    }
}

impl MobMind for PorterMind {
    fn tick(&mut self, senses: MobSenses<'_>, world: &mut dyn MobWorld) -> MobAction {
        if let Some((_, age)) = &mut self.leads {
            *age = age.saturating_add(1);
        }
        let there = senses.target.is_some_and(|to| reaches(senses.feet, to));
        if there && !senses.hurt {
            self.walk = None;
        } else {
            self.plan(&senses, world);
        }
        let speed = SPEED * if senses.hurt { PANIC } else { 1.0 };
        let step = self
            .walk
            .as_mut()
            .and_then(|walk| walk.steer(senses.feet, senses.size[0], speed));
        if step.is_none() {
            self.walk = None;
        }
        let (yaw, mut drive) = step.unwrap_or_else(|| (senses.yaw, Drive::default()));
        drive.floats = true;
        drive.jump |= world.water(block_of(senses.feet));
        MobAction {
            drive,
            ..MobAction::facing(yaw)
        }
    }
}
