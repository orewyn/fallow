//! What pistons need of the level: their block events, the blocks on their way and their sound.

use orewyn::blocks::Moving as Travelling;
use orewyn::chunks::behaviour::{LiveBlocks, Moving, Pos, Side, Sound as Noise, Vary};
use orewyn::prelude::*;

use super::Ground;
use crate::claims::claimed;

fn travelling(moving: &Moving) -> Travelling {
    let mut out = Travelling::new(BlockState(moving.state), moving.facing, moving.extending);
    out.source = moving.source;
    out.progress = moving.progress;
    out.previous = moving.previous;
    out.ticked = moving.ticked;
    out
}

impl Ground<'_, '_> {
    /// The block event `id` of the claimed block at `pos`.
    pub(crate) fn happened(&mut self, pos: Pos, id: u8, param: u8) {
        let Some(state) = self.mine(pos) else {
            return;
        };
        let engine = self.engine;
        // Clients are shown the event before the blocks change, so that they move them too.
        if engine.live.piston_moves(self, pos, id) && !self.allowed(pos, id, param, state) {
            return;
        }
        engine.live.block_event(self, pos, id, param);
    }

    /// Asks whether the piston may move, and shows the clients that it does.
    fn allowed(&mut self, pos: Pos, id: u8, param: u8, state: u32) -> bool {
        let engine = self.engine;
        let Some(to) = engine.live.piston_reach(self, pos, id) else {
            return false;
        };
        let level = self.level.get_mut();
        let shown = level
            .can_move(pos.into(), id, param, to.into())
            .and_then(|may| {
                if may {
                    level.show_event(pos.into(), BlockState(state), id, param)?;
                }
                Ok(may)
            });
        shown.unwrap_or_else(|e| {
            self.report(Err(e));
            false
        })
    }

    /// `state` as its neighbours shape it at `pos`; Orewyn knows no shape of a claimed block.
    pub(super) fn shape_at(&mut self, pos: Pos, state: u32) -> u32 {
        let engine = self.engine;
        if engine.blocks.block_name(state).is_some_and(claimed) {
            return Side::SHAPE_ORDER.into_iter().fold(state, |state, side| {
                engine.live.update_shape(self, pos, state, side)
            });
        }
        let shaped = self.level.get_mut().shaped(pos.into(), BlockState(state));
        shaped.map_or_else(
            |e| {
                self.report(Err(e));
                state
            },
            |shaped| shaped.0,
        )
    }

    pub(super) fn moving_at(&self, pos: Pos) -> Option<Moving> {
        let found = self.level.borrow_mut().moving(pos.into()).ok().flatten()?;
        let mut moving = Moving::new(found.state.0, found.facing, found.extending, found.source);
        moving.progress = found.progress;
        moving.previous = found.previous;
        moving.ticked = found.ticked;
        Some(moving)
    }

    pub(super) fn start_moving(&mut self, pos: Pos, moving: Moving) {
        let done = self
            .level
            .get_mut()
            .set_moving(pos.into(), &travelling(&moving));
        self.report(done);
    }

    pub(super) fn push(&mut self, pos: Pos, moving: &Moving, progress: f32) {
        let done = self
            .level
            .get_mut()
            .push_entities(pos.into(), &travelling(moving), progress);
        self.report(done);
    }

    /// The sound of a piston that extends or contracts.
    pub(super) fn sound(&mut self, pos: Pos, sound: Noise) {
        let name = if sound.id == 0 {
            "block.piston.extend"
        } else {
            "block.piston.contract"
        };
        let level = self.level.get_mut();
        let spread = match sound.vary {
            Vary::Up(spread) => spread,
            _ => 0.0,
        };
        let at: BlockPos = pos.into();
        #[allow(clippy::cast_possible_truncation, reason = "a pitch from 0.6 to 0.85")]
        let pitch = sound.pitch + level.random(at).unit() as f32 * spread;
        let played = Sound::new(name)
            .category(SoundCategory::Block)
            .volume(sound.volume)
            .pitch(pitch);
        let centre = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
        let world = level.world();
        let done = self.ctx.play_sound_at(world, &played, centre);
        self.report(done);
    }
}
