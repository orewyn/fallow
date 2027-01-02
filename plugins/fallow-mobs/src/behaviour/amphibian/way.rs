//! The way of an amphibian: a path through the water, or over land back to it.

use orewyn::chunks::mobs::{MobAction, MobSenses, MobWorld};
use orewyn::chunks::paths::{PathMode, PathQuery};

use super::super::way::{FOLLOW_RANGE, Path, STUCK};
use super::super::{Body, Wanted, block_of, ground};

/// The blocks to each side and up or down within which one on land looks for water, and how
/// often.
const SHORE: [i32; 2] = [6, 2];
const LOOKS_EVERY: u32 = 20;
const TRIES: u32 = 40;
/// The ticks between two paths to something that moves.
const REPATH: u32 = 10;

#[derive(Default)]
pub(super) struct Way {
    path: Option<Path>,
    dry: u32,
}

impl Way {
    pub(super) fn walking(&self) -> bool {
        self.path.is_some()
    }

    pub(super) fn stop(&mut self) {
        self.path = None;
    }

    /// Finds the path that a goal asked for. On land with nothing to do, one back to water.
    pub(super) fn plan(
        &mut self,
        wanted: Option<Wanted>,
        senses: &MobSenses<'_>,
        world: &mut dyn MobWorld,
        body: &mut Body,
    ) {
        let wet = world.water(block_of(senses.feet));
        if !wet && !senses.on_ground {
            return;
        }
        self.dry = if wet { 0 } else { self.dry.wrapping_add(1) };
        let (target, speed) = match wanted {
            Some(Wanted::Follow(feet, speed)) => {
                // A new path to the same place would start behind a wide mob.
                let target = block_of(feet);
                let current = self.path.as_ref();
                if current.is_some_and(|p| p.target == target || p.age < REPATH) {
                    return;
                }
                (Some(target), speed)
            }
            Some(Wanted::Stroll(targets, speed)) => {
                let found = targets.into_iter().find_map(|t| {
                    if wet {
                        world.water(t).then_some(t)
                    } else {
                        ground::standing(world, t)
                    }
                });
                (found, speed)
            }
            Some(_) => return self.stop(),
            // One with an egg stays on land to lay it.
            None if self.path.is_none() && !body.hive.nectar && self.dry % LOOKS_EVERY == 1 => {
                let mut near = (0..TRIES).map(|_| body.block_near(SHORE));
                (near.find(|&b| world.water(b)), 1.0)
            }
            None => return,
        };
        let [width, height, _] = senses.size;
        self.path = target.and_then(|target| {
            let swims = wet && world.water(target);
            let mode = if swims {
                PathMode::Swim
            } else {
                PathMode::Walk
            };
            let mut query = PathQuery::new(0, mode, senses.feet, width, height, target);
            query.follow_range = FOLLOW_RANGE;
            // One with an egg goes right onto its sand: a wide mob that ends a block short
            // of it digs nowhere.
            query.reach = u32::from(!body.hive.nectar);
            (query.on_ground, query.in_water) = (senses.on_ground, wet);
            let found = world.find_path(&query)?;
            Some(Path::new(&found, speed, target))
        });
    }

    /// Takes a step along the path. Returns whether it moves.
    pub(super) fn steer(
        &mut self,
        senses: &MobSenses<'_>,
        wet: bool,
        land: f32,
        action: &mut MobAction,
    ) -> bool {
        let Some(path) = self.path.as_mut() else {
            return false;
        };
        path.age += 1;
        let width = senses.size[0];
        let step = (path.age < STUCK)
            .then(|| {
                if wet {
                    path.walk.swim(senses.feet, width, path.speed)
                } else {
                    path.walk.steer(senses.feet, width, land * path.speed)
                }
            })
            .flatten();
        let Some((yaw, drive)) = step else {
            self.path = None;
            return false;
        };
        (action.yaw, action.drive) = (yaw, drive);
        true
    }
}
