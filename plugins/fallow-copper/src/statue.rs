//! A copper golem statue: a click changes its pose, and an axe wakes the golem of a statue that
//! has not weathered. The rules are those of vanilla 26.4.1.
//!
//! Honeycomb that waxes a statue and an axe that scrapes or unwaxes it are not taken, so
//! Orewyn's rules for copper do that.

use alloc::format;

use orewyn::blocks::{ItemCost, Level};
use orewyn::prelude::*;

use crate::Copper;

/// The statue that wakes: neither weathered nor waxed.
const FRESH: &str = "minecraft:copper_golem_statue";
/// The poses in the order that clicks cycle them.
const POSES: [&str; 4] = ["standing", "sitting", "running", "star"];

/// The value of a property in the text of a state.
fn property<'a>(state: &'a str, key: &str) -> Option<&'a str> {
    let (_, properties) = state.strip_suffix(']')?.split_once('[')?;
    properties
        .split(',')
        .find_map(|p| p.strip_prefix(key)?.strip_prefix('='))
}

fn pose(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, state: &str) -> Result<(), Error> {
    let now = property(state, "copper_golem_pose").unwrap_or_default();
    let turn = POSES.iter().position(|p| *p == now).unwrap_or(0);
    let next = POSES.iter().cycle().nth(turn + 1).unwrap_or(&now);
    let posed = state.replace(
        &format!("copper_golem_pose={now}"),
        &format!("copper_golem_pose={next}"),
    );
    level.set(at, ctx.block_state(&posed)?)?;
    let sound = Sound::new("minecraft:entity.copper_golem.become_statue")
        .category(SoundCategory::Block)
        .seed(ctx.tick().cast_signed());
    let centre = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
    ctx.play_sound_at(level.world(), &sound, centre)
}

/// Puts the golem where its statue was, and the water of a waterlogged one.
fn wake(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, state: &str) -> Result<(), Error> {
    let left = if property(state, "waterlogged") == Some("true") {
        "minecraft:water"
    } else {
        "minecraft:air"
    };
    level.set(at, ctx.block_state(left)?)?;
    let yaw = match property(state, "facing") {
        Some("west") => 90.0,
        Some("north") => 180.0,
        Some("east") => 270.0,
        _ => 0.0,
    };
    let feet = [
        f64::from(at.x) + 0.5,
        f64::from(at.y),
        f64::from(at.z) + 0.5,
    ];
    ctx.summon(level.world(), "copper_golem", feet, yaw, None)
}

impl Copper {
    /// A use of a claimed copper golem statue with `item` in the hand, empty for none. `None`
    /// lets the click go on, so that honeycomb waxes and an axe scrapes or unwaxes.
    pub fn use_block(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        item: &str,
    ) -> Option<ItemCost> {
        let state = ctx.block_state_name(level.get(at)?).ok()?;
        let name = state.split('[').next()?;
        if !name.ends_with("copper_golem_statue") {
            return None;
        }
        let waxed = name.starts_with("minecraft:waxed_");
        let (done, cost) = if item.ends_with("_axe") {
            if name != FRESH {
                return None;
            }
            (wake(ctx, level, at, &state), ItemCost::Damage(1))
        } else if item == "minecraft:honeycomb" && !waxed {
            return None;
        } else {
            (pose(ctx, level, at, &state), ItemCost::Keep)
        };
        if let Err(e) = done {
            ctx.warn(format!("could not use a copper golem statue: {e}"));
        }
        Some(cost)
    }
}
