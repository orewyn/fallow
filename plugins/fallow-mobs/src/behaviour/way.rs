//! The way of one animal: the path that a goal asked for, and the steps along it.

use alloc::borrow::ToOwned;
use orewyn::chunks::{BlockPos, Vec3};

use orewyn::chunks::mobs::{MobSenses, MobWorld};
use orewyn::chunks::paths::{FoundPath, PathMode, PathQuery};
use orewyn::chunks::physics::Drive;
use orewyn::mobs::Walk;

use super::{Mind, Wanted, block_of, ground, hover};

/// How long a path may be: the `follow_range` attribute.
pub(super) const FOLLOW_RANGE: f32 = 16.0;
/// A path that is not walked in this many ticks is given up.
pub(super) const STUCK: u32 = 200;
/// The ticks between two paths to someone who moves.
const REPATH: u32 = 10;

/// The path that a mob walks.
pub(super) struct Path {
    pub(super) walk: Walk,
    pub(super) speed: f32,
    target: BlockPos,
    /// Whether it leads to someone, and not to a place of a stroll.
    follows: bool,
    pub(super) age: u32,
    /// Where a climber heads once the nodes are walked: into the wall below its target.
    climb_to: Option<BlockPos>,
}

impl Path {
    /// The walk of `found`, which leads to the place `target`.
    pub(super) fn new(found: &FoundPath, speed: f32, target: BlockPos) -> Self {
        Self {
            walk: Walk::new(found),
            speed,
            target,
            follows: false,
            age: 0,
            climb_to: None,
        }
    }
}

impl Mind {
    /// Finds the path that a goal asked for.
    pub(super) fn plan(&mut self, senses: &MobSenses<'_>, world: &mut dyn MobWorld) {
        let in_water = world.water(block_of(senses.feet));
        // A mob that falls waits for the ground.
        let flies = self.flight.is_some();
        if !flies && !senses.on_ground && !in_water {
            return;
        }
        let (targets, speed, follows) = match self.body.wanted.take() {
            None => return,
            // A jump is taken before this.
            Some(Wanted::Stay | Wanted::Teleport(_)) => return self.path = None,
            Some(Wanted::Stroll(targets, speed)) => {
                let stands = targets.into_iter().find_map(|t| ground::standing(world, t));
                (stands, speed, false)
            }
            Some(Wanted::Hover(targets)) => (hover::spot(world, &targets), 1.0, false),
            Some(Wanted::Follow(feet, speed)) => {
                let target = block_of(feet);
                let current = self.path.as_ref();
                if current.is_some_and(|p| p.follows && (p.target == target || p.age < REPATH)) {
                    return;
                }
                (Some(target), speed, true)
            }
        };
        let [width, height, _] = senses.size;
        self.path = targets.and_then(|target| {
            let mode = match (flies, self.hostile.is_some_and(|h| h.climbs)) {
                (true, _) => PathMode::Fly,
                (false, true) => PathMode::Climb,
                (false, false) => PathMode::Walk,
            };
            let mut query = PathQuery::new(0, mode, senses.feet, width, height, target);
            (query.follow_range, query.can_float) = (self.follow_range, !flies);
            if flies {
                query.costs.push(("water".to_owned(), -1.0));
                query.seed = u64::from(self.body.random.next_below(u32::MAX));
            }
            (query.on_ground, query.in_water) = (senses.on_ground, in_water);
            query.can_open_doors = senses.breaks_doors;
            let found = world.find_path(&query)?;
            Some(Path {
                follows,
                climb_to: found.climb_to,
                ..Path::new(&found, speed, target)
            })
        });
    }

    /// Where a goal asked to jump to, if there is a place to stand.
    pub(super) fn jump(&mut self, world: &dyn MobWorld) -> Option<Vec3> {
        let Some(Wanted::Teleport(places)) = &self.body.wanted else {
            return None;
        };
        let to = ground::landing(world, places)?;
        (self.body.wanted, self.path) = (None, None);
        Some(to)
    }

    pub(super) fn walk(&mut self, senses: &MobSenses<'_>) -> Option<(f32, Drive)> {
        let path = self.path.as_mut()?;
        path.age += 1;
        // The flying speed in the air, the walking speed on the ground.
        let speed = match self.flight {
            Some(flying) if !senses.on_ground => flying,
            _ => self.speed,
        } * path.speed;
        let step = (path.age < STUCK)
            .then(|| {
                let width = senses.size[0];
                let walked = path.walk.steer(senses.feet, width, speed);
                walked.or_else(|| path.climb_to.and_then(|to| climb(senses, to, speed)))
            })
            .flatten();
        if step.is_none() {
            self.path = None;
        }
        step
    }
}

/// The way of a climber past the end of its path, as `WallClimberNavigation`: straight for
/// `to`, up whatever wall is in between. `None` once it is there or above it.
fn climb(senses: &MobSenses<'_>, to: BlockPos, speed: f32) -> Option<(f32, Drive)> {
    let width = f64::from(senses.size[0]);
    let [x, y, z] = [to.x, to.y, to.z].map(f64::from);
    let off = Vec3::new(x + 0.5, y, z + 0.5) - senses.feet;
    let flat = off.x * off.x + off.z * off.z;
    // Vanilla also stops within a width of the block, and coasts over the edge of a wall. Here
    // it pushes on until it is up, as a spider that stops short of the top falls.
    if flat < width * width && off.y <= 0.0 {
        return None;
    }
    #[expect(clippy::cast_possible_truncation, reason = "an angle in degrees fits")]
    let yaw = libm::atan2(off.z, off.x).to_degrees() as f32 - 90.0;
    let drive = Drive {
        ahead: speed,
        speed,
        floats: true,
        ..Drive::default()
    };
    Some((yaw, drive))
}
