//! The way of one townsfolk: a path, and the steps along it.

use orewyn::chunks::BlockPos;
use orewyn::chunks::mobs::{MobSenses, MobWorld};
use orewyn::chunks::paths::{PathMode, PathQuery};
use orewyn::chunks::physics::Drive;
use orewyn::mobs::Walk;

use super::super::ground;
use super::RUN;

/// The `follow_range` attribute of a villager.
const FOLLOW_RANGE: f32 = 48.0;
/// A path that is not walked in this many ticks is given up.
const STUCK: u32 = 600;
/// The ticks before another path to the same place, when none led there.
const AGAIN: u32 = 40;

#[derive(Debug)]
struct Path {
    walk: Walk,
    speed: f32,
    target: BlockPos,
    age: u32,
}

/// The path that a mob walks.
#[derive(Debug, Default)]
pub(super) struct Walker {
    path: Option<Path>,
    wait: u32,
}

impl Walker {
    pub(super) const fn walking(&self) -> bool {
        self.path.is_some()
    }

    pub(super) fn running(&self) -> bool {
        self.path.as_ref().is_some_and(|p| p.speed >= RUN)
    }

    pub(super) fn stop(&mut self) {
        self.path = None;
    }

    fn find(
        &mut self,
        senses: &MobSenses<'_>,
        world: &mut dyn MobWorld,
        target: BlockPos,
        speed: f32,
    ) {
        let [width, height, _] = senses.size;
        let mut query = PathQuery::new(0, PathMode::Walk, senses.feet, width, height, target);
        (query.follow_range, query.can_float) = (FOLLOW_RANGE, true);
        (query.on_ground, query.can_open_doors) = (senses.on_ground, true);
        self.path = world.find_path(&query).map(|found| Path {
            walk: Walk::new(&found),
            speed,
            target,
            age: 0,
        });
    }

    /// Walks to the block `target`, keeping the way that already leads there.
    pub(super) fn follow(
        &mut self,
        senses: &MobSenses<'_>,
        world: &mut dyn MobWorld,
        target: BlockPos,
        speed: f32,
    ) {
        self.wait = self.wait.saturating_sub(1);
        let kept = self.path.as_ref();
        if kept.is_some_and(|p| p.target == target && p.speed >= speed) || self.wait > 0 {
            return;
        }
        if senses.on_ground {
            self.wait = AGAIN;
            self.find(senses, world, target, speed);
        }
    }

    /// Walks to the first of `targets` that it can stand on.
    pub(super) fn stroll(
        &mut self,
        senses: &MobSenses<'_>,
        world: &mut dyn MobWorld,
        mut targets: impl Iterator<Item = BlockPos>,
        speed: f32,
    ) {
        if !senses.on_ground {
            return;
        }
        if let Some(target) = targets.find_map(|t| ground::standing(world, t)) {
            self.find(senses, world, target, speed);
        }
    }

    /// The yaw and the drive of the next step.
    pub(super) fn step(&mut self, senses: &MobSenses<'_>) -> Option<(f32, Drive)> {
        let path = self.path.as_mut()?;
        path.age += 1;
        let step = (path.age < STUCK)
            .then(|| path.walk.steer(senses.feet, senses.size[0], path.speed))
            .flatten();
        if step.is_none() {
            self.path = None;
        }
        step
    }
}
