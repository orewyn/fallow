//! The hooks of the blocks that grow, which replace orewyn's own rules.

use alloc::sync::Arc;

use fallow_world_gen::biome::BiomeTemperature;
use orewyn::blocks::Level;
use orewyn::chunks::ticks::TickRandom;
use orewyn::prelude::*;

use crate::rules::{self, Cx, Dice, Trees};
use fallow_blocks::{View, apply};
use fallow_world_gen::running::Data;
use fallow_world_gen::running::World;

/// Vanilla's rules of growing blocks. The data is read on the first call.
#[derive(Default)]
pub struct Growth {
    data: Option<(Data, Trees)>,
}

/// What a hook was asked for.
#[derive(Clone, Copy)]
enum Hook {
    Random,
    Scheduled,
    BoneMeal,
}

impl Growth {
    /// A random tick.
    pub fn random_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.run(ctx, level, at, Hook::Random);
    }

    /// A scheduled tick.
    pub fn scheduled_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.run(ctx, level, at, Hook::Scheduled);
    }

    /// One dose of bone meal; whether the block takes it.
    pub fn bone_meal(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> bool {
        self.run(ctx, level, at, Hook::BoneMeal)
    }

    fn run(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, hook: Hook) -> bool {
        if self.data.is_none() {
            match Data::load(|tag| ctx.block_tag(tag).ok()) {
                Ok(mut data) => {
                    climates(ctx, &mut data);
                    let trees = Trees(Arc::clone(&data.lib));
                    self.data = Some((data, trees));
                }
                Err(e) => ctx.warn(format!("could not read the vanilla data: {e}")),
            }
        }
        let Some((data, trees)) = &self.data else {
            return false;
        };
        let Some(state) = level.get(at) else {
            return false;
        };
        let random = level.random(at).next_u64();
        let mut random = TickRandom::new(&[random]);
        let view = View::new(ctx, level);
        let cx = Cx {
            w: World { data, view: &view },
            trees,
            pos: [at.x, at.y, at.z],
            state: state.0,
        };
        let mut dice = Dice(&mut random);
        let reaction = match hook {
            Hook::BoneMeal => rules::bonemeal(cx, &mut dice),
            Hook::Random => rules::rules(&cx.w, cx.state)
                .filter(|r| r.ticks(&cx.w, cx.state))
                .map(|r| r.random(cx, &mut dice)),
            Hook::Scheduled => rules::rules(&cx.w, cx.state).map(|r| r.scheduled(cx, &mut dice)),
        };
        let Some(reaction) = reaction else {
            return false;
        };
        apply(ctx, level, reaction);
        true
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
