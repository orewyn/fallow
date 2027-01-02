//! The moves of a tick, counted together, with one call for the blocks of each
//! world.

use alloc::collections::BTreeMap;

use orewyn::prelude::*;

use crate::custom;
use crate::travel::{Move, Surface, travel};

/// How far the eyes of a standing player are above its feet.
const EYES: f64 = 1.62;
/// Vanilla takes no longer move of one packet, squared: a longer one is no move of
/// the player, such as the first one after it leaves a vehicle.
const LONGEST: f64 = 100.0;
/// The same for a glide.
const LONGEST_GLIDE: f64 = 300.0;

/// A move that is not counted yet.
#[derive(Debug, Clone, Copy)]
struct Kept {
    player: PlayerHandle,
    from: [f64; 3],
    to: [f64; 3],
    squared: f64,
    on_ground: bool,
    jumped: bool,
}

#[derive(Debug, Default)]
pub(crate) struct Moves {
    /// The kept moves by world. A world stays with no moves, so that its name is
    /// copied only once.
    worlds: BTreeMap<String, Vec<Kept>>,
    surfaces: BTreeMap<BlockState, Surface>,
}

impl Moves {
    pub(crate) fn keep(
        &mut self,
        world: &str,
        player: PlayerHandle,
        [from, to]: [[f64; 3]; 2],
        on_ground: bool,
        jumped: bool,
    ) {
        let squared: f64 = (0..3).map(|i| (to[i] - from[i]) * (to[i] - from[i])).sum();
        // No stance allows more than a glide does.
        if squared == 0.0 || squared > LONGEST_GLIDE {
            return;
        }
        let kept = Kept {
            player,
            from,
            to,
            squared,
            on_ground,
            jumped,
        };
        match self.worlds.get_mut(world) {
            Some(moves) => moves.push(kept),
            None => {
                self.worlds.insert(world.into(), alloc::vec![kept]);
            }
        }
    }

    /// The player of each kept move.
    pub(crate) fn players(&self) -> Vec<PlayerHandle> {
        self.worlds.values().flatten().map(|k| k.player).collect()
    }

    /// Counts the distances and jumps of the kept moves of `who`, or of every
    /// player, and forgets those moves.
    pub(crate) fn count(
        &mut self,
        ctx: &mut Ctx,
        who: Option<PlayerHandle>,
        stance_of: impl Fn(PlayerHandle) -> Stance,
    ) -> Result<(), Error> {
        for (world, kept) in &mut self.worlds {
            let (moves, others): (Vec<_>, Vec<_>) = core::mem::take(kept)
                .into_iter()
                .partition(|k| who.is_none_or(|who| k.player == who));
            *kept = others;
            if moves.is_empty() {
                continue;
            }
            let world = ctx.world(world)?;
            let at: Vec<_> = moves.iter().flat_map(|kept| blocks_of(kept.to)).collect();
            let states = ctx.blocks(world, &at)?;
            let (states, _) = states.as_chunks::<2>();
            for (kept, &[eyes, feet]) in moves.iter().zip(states) {
                let stance = stance_of(kept.player);
                let longest = if stance.gliding {
                    LONGEST_GLIDE
                } else {
                    LONGEST
                };
                if kept.squared > longest {
                    continue;
                }
                if kept.jumped {
                    custom(ctx, kept.player, "minecraft:jump", 1)?;
                }
                let step = Move {
                    from: kept.from,
                    to: kept.to,
                    on_ground: kept.on_ground,
                    stance,
                    eyes: surface(&mut self.surfaces, ctx, eyes)?,
                    feet: surface(&mut self.surfaces, ctx, feet)?,
                };
                if let Some((key, distance)) = travel(&step) {
                    custom(ctx, kept.player, key, distance)?;
                }
            }
        }
        Ok(())
    }
}

/// The blocks at the eyes and at the feet of a player at `at`.
fn blocks_of(at: [f64; 3]) -> [[i32; 3]; 2] {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a block coordinate; saturates"
    )]
    let block = |y: f64| [at[0], y, at[2]].map(|v| libm::floor(v) as i32);
    [block(at[1] + EYES), block(at[1])]
}

/// The surface of a block; `Other` where no chunk is loaded.
fn surface(
    known: &mut BTreeMap<BlockState, Surface>,
    ctx: &mut Ctx,
    state: Option<BlockState>,
) -> Result<Surface, Error> {
    let Some(state) = state else {
        return Ok(Surface::Other);
    };
    if let Some(&surface) = known.get(&state) {
        return Ok(surface);
    }
    let name = ctx.block_state_name(state)?;
    let climbable = ctx.block_tagged(&name, "minecraft:climbable")?;
    let surface = Surface::of(&name, climbable);
    known.insert(state, surface);
    Ok(surface)
}
