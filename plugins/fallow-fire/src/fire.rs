//! The hooks of fire and lava.

use fallow_blocks::{View, apply};
use fallow_world_gen::biome::BiomeTemperature;
use fallow_world_gen::running::{Data, World};
use orewyn::blocks::Level;
use orewyn::chunks::ticks::{Reaction, TickRandom};
use orewyn::prelude::*;

/// What a flame takes from the world it burns in.
#[derive(Clone, Copy)]
pub(crate) struct Burning {
    /// 0 for peaceful to 3 for hard.
    pub difficulty: u32,
    /// The tag of the blocks that fire burns on for ever in this dimension.
    pub forever: &'static str,
}

impl Burning {
    fn of(ctx: &Ctx, world: WorldHandle) -> Self {
        let forever = match ctx.dimension(world).as_deref() {
            Ok("minecraft:the_nether") => "infiniburn_nether",
            Ok("minecraft:the_end") => "infiniburn_end",
            _ => "infiniburn_overworld",
        };
        Self {
            // Normal where the world has not started yet.
            difficulty: ctx.difficulty(world).map_or(2, |d| d as u32),
            forever,
        }
    }
}

/// Vanilla's rules of fire and lava. The data is read on the first call.
#[derive(Default)]
pub struct Fire {
    data: Option<Data>,
}

impl Fire {
    /// A scheduled tick of fire.
    pub fn scheduled_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        let burning = Burning::of(ctx, level.world());
        self.run(ctx, level, at, |w, pos, state, random| {
            crate::spread::tick(w, pos, state, random, burning)
        });
    }

    /// A random tick of lava.
    pub fn random_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.run(ctx, level, at, |w, pos, _, random| {
            crate::lava::tick(w, pos, random)
        });
    }

    fn run(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        rule: impl FnOnce(&World<'_>, [i32; 3], u32, &mut TickRandom) -> Reaction,
    ) {
        // Both reads at once pass the deadline of a call, so the first call only loads, and a
        // flame comes back a tick later.
        if self.data.is_none() {
            match Data::load(|tag| ctx.block_tag(tag).ok()) {
                Ok(mut data) => {
                    climates(ctx, &mut data);
                    self.data = Some(data);
                }
                Err(e) => ctx.warn(format!("could not read the vanilla data: {e}")),
            }
            if let Err(e) = level.schedule(at, 1, 0) {
                ctx.warn(format!("could not schedule a tick: {e}"));
            }
            return;
        }
        let (Some(data), Some(state)) = (&mut self.data, level.get(at)) else {
            return;
        };
        if data.flammable.is_empty()
            && let Err(e) = data.read_fire()
        {
            ctx.warn(format!("could not read the vanilla data: {e}"));
            return;
        }
        let random = level.random(at).next_u64();
        let mut random = TickRandom::new(&[random]);
        let view = View::new(ctx, level);
        let w = World { data, view: &view };
        let reaction = rule(&w, [at.x, at.y, at.z], state.0, &mut random);
        apply(ctx, level, reaction);
    }
}

/// Reads rain and humidity by the host's biome IDs, and keeps what the data files gave where it
/// names none.
fn climates(ctx: &mut Ctx, data: &mut Data) {
    let rows = fallow_blocks::climates(ctx);
    if rows.is_empty() {
        return;
    }
    data.climates = rows
        .iter()
        .map(|c| {
            c.precipitation
                .then(|| BiomeTemperature::new(c.temperature, c.frozen))
        })
        .collect();
    data.humid = rows.iter().map(|c| c.increased_fire_burnout).collect();
}
