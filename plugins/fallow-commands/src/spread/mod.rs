//! `/spreadplayers`, with vanilla's messages. It runs over several ticks when a chunk has to
//! load, when there are many columns to read, or when the rotation of an entity has to be read.

mod columns;
mod positions;
mod targets;
mod words;

use alloc::format;

use orewyn::cmd::Entity;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

use columns::{Columns, Heights, Landing};
use positions::{Square, average_distance, relax, scatter};
use targets::Targets;
use words::{failure, success};

/// The most passes of vanilla.
const PASSES: u32 = 10_000;
/// The pairs of positions that one tick compares, so that a crowd does not overrun the tick.
const PAIRS_A_TICK: usize = 1_000_000;
/// The steps a job takes at most. A command that waits ends after 100 ticks.
const STEPS: u32 = 90;

/// What `/spreadplayers` is asked to do.
#[derive(Debug, Clone, Copy)]
pub struct SpreadRequest {
    /// The `x` and `z` in the middle.
    pub center: [f64; 2],
    /// The least distance between two positions.
    pub distance: f64,
    /// How far from the middle a position is, on each axis.
    pub range: f64,
    /// The y that entities land under, the top of the world when `None`.
    pub max_height: Option<i32>,
    /// Whether the players of a team land together.
    pub teams: bool,
}

/// One run of `/spreadplayers`.
#[derive(Debug)]
pub struct SpreadJob {
    world: String,
    request: SpreadRequest,
    heights: Heights,
    targets: Targets,
    square: Square,
    random: Random,
    positions: Vec<[f64; 2]>,
    columns: Columns,
    passes: u32,
    steps: u32,
    /// Whether the last pass moved nothing, so that the columns are to be checked.
    settled: bool,
    closest: f64,
}

/// The block that a position is in.
#[allow(
    clippy::cast_possible_truncation,
    reason = "a position is inside the world border"
)]
fn block_of(at: [f64; 2]) -> [i32; 2] {
    at.map(|v| libm::floor(v) as i32)
}

/// A number that tells the targets of one run from those of another.
fn seed(targets: &[Entity]) -> u64 {
    targets
        .iter()
        .flat_map(|t| t.uuid.to_string().into_bytes())
        .fold(0, |seed, byte| {
            seed.wrapping_mul(31).wrapping_add(byte.into())
        })
}

impl SpreadJob {
    /// Starts `/spreadplayers` in `world` for `targets`.
    ///
    /// # Errors
    ///
    /// When the height limit is below the world, with vanilla's message, or a handle is gone.
    pub fn new(
        ctx: &mut Ctx,
        world: &str,
        request: SpreadRequest,
        targets: &[Entity],
    ) -> Result<Self, Error> {
        let handle = ctx.world(world)?;
        let (min, top) = match ctx.dimension(handle)?.as_str() {
            "minecraft:the_nether" | "minecraft:the_end" => (0, 256),
            _ => (-64, 320),
        };
        let max = request.max_height.unwrap_or(top);
        if max < min {
            let why =
                format!("Invalid maxHeight '{max}'; expected higher than world minimum {min}");
            return Err(Error::from(why));
        }
        let targets_named = targets;
        let targets = Targets::new(ctx, targets, request.teams)?;
        let square = Square::around(request.center, request.range);
        // So that two runs in one tick scatter differently.
        let mut random = ctx.random(seed(targets_named));
        let positions = scatter(targets.positions(), &square, &mut random);
        Ok(Self {
            world: world.into(),
            request,
            heights: Heights { min, max },
            targets,
            square,
            random,
            positions,
            columns: Columns::default(),
            passes: 0,
            steps: 0,
            settled: false,
            closest: 0.0,
        })
    }

    /// Takes the rotation of an entity that the job asked for. Returns whether it was one.
    pub fn answer(&mut self, reply: &Answer<Vec<Tag>>) -> bool {
        self.targets.answer(reply)
    }

    /// Goes on. `None` while it waits, for the next tick, else the number of positions and
    /// what vanilla says.
    ///
    /// # Errors
    ///
    /// When the positions cannot be spread, with vanilla's message, or a handle is gone.
    pub fn step(&mut self, ctx: &mut Ctx) -> Result<Option<(u32, Text)>, Error> {
        let world = ctx.world(&self.world)?;
        self.steps += 1;
        self.columns.next_tick();
        let done = self.settle(ctx, world).and_then(|landings| match landings {
            Some(landings) if !self.targets.waits() => self.place(ctx, world, &landings).map(Some),
            _ if self.steps >= STEPS => Err(self.failure()),
            _ => Ok(None),
        });
        if !matches!(done, Ok(None)) {
            self.columns.release(ctx, world)?;
        }
        done
    }

    /// Passes over the positions until each one is apart and safe. `None` when it has to go
    /// on in a later tick.
    fn settle(&mut self, ctx: &mut Ctx, world: WorldHandle) -> Result<Option<Vec<Landing>>, Error> {
        let pairs = self.positions.len().pow(2).max(1);
        let mut left = (PAIRS_A_TICK / pairs).max(1);
        loop {
            if self.settled {
                let Some(landings) = self.check(ctx, world)? else {
                    return Ok(None);
                };
                if landings.iter().all(|l| l.safe) {
                    return Ok(Some(landings));
                }
                for (at, landing) in self.positions.iter_mut().zip(&landings) {
                    if !landing.safe {
                        *at = self.square.random(&mut self.random);
                    }
                }
                self.settled = false;
            }
            if self.passes >= PASSES {
                return Err(self.failure());
            }
            if left == 0 {
                return Ok(None);
            }
            left -= 1;
            self.passes += 1;
            let pass = relax(
                &mut self.positions,
                self.request.distance,
                &self.square,
                &mut self.random,
            );
            self.closest = pass.closest;
            self.settled = !pass.moved;
        }
    }

    /// The landing of each position, `None` when a chunk has still to load.
    fn check(&mut self, ctx: &mut Ctx, world: WorldHandle) -> Result<Option<Vec<Landing>>, Error> {
        let mut landings = Vec::with_capacity(self.positions.len());
        for &at in &self.positions {
            let landing = self
                .columns
                .landing(ctx, world, self.heights, block_of(at))?;
            landings.extend(landing);
        }
        Ok((landings.len() == self.positions.len()).then_some(landings))
    }

    fn place(
        &self,
        ctx: &mut Ctx,
        world: WorldHandle,
        landings: &[Landing],
    ) -> Result<(u32, Text), Error> {
        let spots: Vec<Vec3> = self
            .positions
            .iter()
            .zip(landings)
            .map(|(&at, landing)| {
                let [x, z] = block_of(at);
                Vec3::new(f64::from(x) + 0.5, f64::from(landing.y), f64::from(z) + 0.5)
            })
            .collect();
        self.targets.send(ctx, world, &spots)?;
        let count = u32::try_from(self.positions.len()).unwrap_or(u32::MAX);
        let average = average_distance(&self.positions, self.targets.taken());
        Ok((count, success(&self.request, count, average)))
    }

    fn failure(&self) -> Error {
        failure(&self.request, self.positions.len(), self.closest)
    }
}
