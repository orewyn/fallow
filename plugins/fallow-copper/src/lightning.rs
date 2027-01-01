//! A lightning bolt cleans weathered copper around where it struck, as vanilla's
//! `LightningBolt`.

use alloc::format;

use orewyn::blocks::Level;
use orewyn::prelude::*;

use crate::Copper;
use crate::ageing::{age_of, block_of};
use crate::turn::unwaxed;

/// The level event of the particles of copper that is cleaned.
const SPARKS: i32 = 3002;
/// The places around that a step of the cleaning walk looks at.
const LOOKS: u32 = 10;

/// A number in `-1..=1`.
fn nudge(random: &mut Random) -> i32 {
    i32::try_from(random.below(3)).unwrap_or(1) - 1
}

/// The name and the properties of the block at `at`.
fn text(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> Option<String> {
    let state = level.get(at)?;
    ctx.block_state_name(state).ok()
}

fn name(text: &str) -> &str {
    text.split('[').next().unwrap_or(text)
}

/// Sets the copper of `text` at `at` to the age that `to` gives it, if any.
fn weather(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    text: &str,
    to: impl Fn(u8) -> Option<u8>,
) -> Result<(), Error> {
    let block = name(text);
    let Some((age, family)) = age_of(block) else {
        return Ok(());
    };
    let Some(new) = to(age) else {
        return Ok(());
    };
    let properties = text.strip_prefix(block).unwrap_or_default();
    let state = ctx.block_state(&format!("{}{properties}", block_of(new, family)))?;
    level.set(at, state)
}

/// The struck copper loses every stage, and short random walks from it take one stage off
/// what they pass. Waxed copper keeps its own, but walks start from it too.
fn clean(ctx: &mut Ctx, level: &mut Level<'_>, struck: BlockPos) -> Result<(), Error> {
    let Some(first) = text(ctx, level, struck) else {
        return Ok(());
    };
    if age_of(name(&first)).is_none() && unwaxed(name(&first)).is_none() {
        return Ok(());
    }
    weather(ctx, level, struck, &first, |age| (age > 0).then_some(0))?;
    let mut random = level.random(struck);
    for _ in 0..random.below(3) + 3 {
        let mut at = struck;
        for _ in 0..=random.below(8) {
            let found = (0..LOOKS).find_map(|_| {
                let next = BlockPos {
                    x: at.x.saturating_add(nudge(&mut random)),
                    y: at.y.saturating_add(nudge(&mut random)),
                    z: at.z.saturating_add(nudge(&mut random)),
                };
                let found = text(ctx, level, next)?;
                age_of(name(&found)).is_some().then_some((next, found))
            });
            let Some((next, found)) = found else {
                break;
            };
            weather(ctx, level, next, &found, |age| age.checked_sub(1))?;
            level.effect(next, SPARKS, -1)?;
            at = next;
        }
    }
    Ok(())
}

impl Copper {
    /// A lightning bolt came down on a claimed block of copper. Returns `true`, which takes
    /// the strike, so that the core cleans nothing.
    pub fn lightning_struck(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> bool {
        if let Err(e) = clean(ctx, level, at) {
            ctx.warn(format!("lightning could not clean copper: {e}"));
        }
        true
    }
}
