//! What honeycomb and an axe turn copper into, as vanilla's `HoneycombItem` and `AxeItem`.

use alloc::format;

use orewyn::prelude::*;

use crate::ageing::{age_of, block_of};

/// One change of a block of copper.
#[derive(Clone, Copy)]
pub(crate) enum Change {
    Wax,
    /// One stage less weathered.
    Scrape,
    Unwax,
}

impl Change {
    /// The block that the change turns the block of the name into.
    fn named(self, name: &str) -> Option<String> {
        match self {
            Self::Wax => age_of(name)
                .and_then(|_| name.strip_prefix("minecraft:"))
                .map(|rest| format!("minecraft:waxed_{rest}")),
            Self::Scrape => {
                let (age, family) = age_of(name)?;
                Some(block_of(age.checked_sub(1)?, family))
            }
            Self::Unwax => unwaxed(name),
        }
    }

    /// The level event of the particles, and the sound.
    pub(crate) const fn effects(self) -> (i32, &'static str) {
        match self {
            Self::Wax => (3003, "minecraft:item.honeycomb.wax_on"),
            Self::Unwax => (3004, "minecraft:item.axe.wax_off"),
            Self::Scrape => (3005, "minecraft:item.axe.scrape"),
        }
    }
}

/// The copper block that the waxed block of the name holds.
pub(crate) fn unwaxed(name: &str) -> Option<String> {
    let rest = format!("minecraft:{}", name.strip_prefix("minecraft:waxed_")?);
    age_of(&rest).is_some().then_some(rest)
}

/// The value of a property in the text of a state.
pub(crate) fn property<'a>(state: &'a str, key: &str) -> Option<&'a str> {
    let (_, properties) = state.strip_suffix(']')?.split_once('[')?;
    properties
        .split(',')
        .find_map(|p| p.strip_prefix(key)?.strip_prefix('='))
}

/// The step to the other half of a double chest, by its side and the way it faces.
fn to_other_half(state: &str) -> Option<(i32, i32)> {
    let right = match property(state, "type")? {
        "left" => false,
        "right" => true,
        _ => return None,
    };
    let (x, z) = match property(state, "facing")? {
        "north" => (1, 0),
        "east" => (0, 1),
        "south" => (-1, 0),
        "west" => (0, -1),
        _ => return None,
    };
    Some(if right { (-x, -z) } else { (x, z) })
}

/// The state that `change` makes of the state of `text`, with its properties.
fn changed(ctx: &mut Ctx, text: &str, change: Change) -> Option<BlockState> {
    let (name, properties) = text.split_at(text.find('[').unwrap_or(text.len()));
    let new = change.named(name)?;
    ctx.block_state(&format!("{new}{properties}")).ok()
}

/// The blocks that `change` of the block at `at` sets: both halves of a double chest at once,
/// so that neither sees a partner of another block. A door's other half follows by its shape
/// update. Empty when the change does not apply. `read` gives the state of a block.
pub(crate) fn turned(
    ctx: &mut Ctx,
    at: BlockPos,
    change: Change,
    mut read: impl FnMut(&mut Ctx, BlockPos) -> Option<BlockState>,
) -> Vec<(BlockPos, BlockState)> {
    let mut text = |ctx: &mut Ctx, at| {
        let state = read(ctx, at)?;
        ctx.block_state_name(state).ok()
    };
    let Some(first) = text(ctx, at) else {
        return Vec::new();
    };
    let Some(state) = changed(ctx, &first, change) else {
        return Vec::new();
    };
    let mut blocks = Vec::from([(at, state)]);
    if let Some((dx, dz)) = to_other_half(&first) {
        let other = BlockPos {
            x: at.x.saturating_add(dx),
            z: at.z.saturating_add(dz),
            ..at
        };
        if let Some(state) = text(ctx, other).and_then(|t| changed(ctx, &t, change)) {
            blocks.push((other, state));
        }
    }
    blocks
}

/// The sound of a change of the block at `at`.
pub(crate) fn sound(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
    change: Change,
) -> Result<(), Error> {
    let sound = Sound::new(change.effects().1)
        .category(SoundCategory::Block)
        .seed(ctx.tick().cast_signed());
    let centre = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
    ctx.play_sound_at(world, &sound, centre)
}
