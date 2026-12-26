//! The hooks of fire and lava.

use fallow_blocks::{View, apply};
use fallow_world_gen::running::{Data, World};
use orewyn::blocks::Level;
use orewyn::chunks::ticks::{Reaction, TickRandom};
use orewyn::prelude::*;

/// Vanilla's rules of fire and lava. The data is read on the first call.
#[derive(Default)]
pub struct Fire {
    data: Option<Data>,
}

impl Fire {
    /// A scheduled tick of fire.
    pub fn scheduled_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.run(ctx, level, at, |w, pos, state, random| {
            crate::spread::tick(w, pos, state, random)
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
            match Data::load() {
                Ok(data) => self.data = Some(data),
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
