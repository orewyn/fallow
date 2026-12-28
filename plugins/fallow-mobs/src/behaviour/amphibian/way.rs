//! The way of an amphibian: a path through the water, or over land back to it.

use orewyn::chunks::mobs::{MobAction, MobSenses, MobWorld};
use orewyn::chunks::paths::{PathMode, PathQuery};
use orewyn::chunks::ticks::TickRandom;
use orewyn::mobs::block_of;

use super::super::way::{FOLLOW_RANGE, Path, STUCK};
use super::super::{Wanted, ground};

/// The `movement_speed` on land: the attribute of 1 at vanilla's modifier.
const LAND: f32 = 0.15;
/// The blocks to each side within which one on land looks for water, and how often.
const SHORE: i32 = 6;
const LOOKS_EVERY: u32 = 20;
const TRIES: u32 = 40;
/// The ticks between two paths to something that moves.
const REPATH: u32 = 10;

#[derive(Default)]
pub(super) struct Way {
    path: Option<Path>,
    dry: u32,
}

/// A few blocks around `feet`, of which some may hold water.
fn shore(feet: [f64; 3], random: &mut TickRandom) -> impl Iterator<Item = [i32; 3]> {
    let [x, y, z] = block_of(feet);
    (0..TRIES).map(move |_| {
        let side = random.next_between(-SHORE, SHORE);
        let across = random.next_between(-SHORE, SHORE);
        [x + side, y - 1 - random.next_between(-1, 1), z + across]
    })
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
        random: &mut TickRandom,
    ) {
        let wet = world.water(block_of(senses.feet));
        if !wet && !senses.on_ground {
            return;
        }
        self.dry = if wet { 0 } else { self.dry.wrapping_add(1) };
        let (target, speed) = match wanted {
            Some(Wanted::Follow(feet, speed)) => {
                if self.path.as_ref().is_some_and(|p| p.age < REPATH) {
                    return;
                }
                (Some(block_of(feet)), speed)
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
            None if self.path.is_none() && self.dry % LOOKS_EVERY == 1 => {
                (shore(senses.feet, random).find(|&b| world.water(b)), 1.0)
            }
            None => return,
        };
        let [width, height, _] = senses.size;
        self.path = target.and_then(|target| {
            let mode = if wet { PathMode::Swim } else { PathMode::Walk };
            let mut query = PathQuery::new(0, mode, senses.feet, width, height, target);
            query.follow_range = FOLLOW_RANGE;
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
                    path.walk.steer(senses.feet, width, LAND * path.speed)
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
