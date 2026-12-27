//! `/setblock` and `/fill`, with vanilla's messages and limit.

use alloc::format;

use orewyn::prelude::*;

/// The most blocks of one command when the game rule cannot be read.
const LIMIT: u64 = 32_768;

/// The box between two corners, both of them included.
#[derive(Debug, Clone, Copy)]
pub struct Area {
    low: [i32; 3],
    high: [i32; 3],
}

impl Area {
    /// The box with these corners.
    #[must_use]
    pub fn new(from: [i32; 3], to: [i32; 3]) -> Self {
        let mut low = from;
        let mut high = to;
        for axis in 0..3 {
            low[axis] = from[axis].min(to[axis]);
            high[axis] = from[axis].max(to[axis]);
        }
        Self { low, high }
    }

    pub(crate) fn size(self) -> u64 {
        (0..3)
            .map(|a| u64::from(self.high[a].abs_diff(self.low[a])) + 1)
            .fold(1, u64::saturating_mul)
    }

    pub(crate) fn corners(self) -> [[i32; 3]; 2] {
        [self.low, self.high]
    }

    /// The box of the same size whose lowest corner is `low`.
    pub(crate) fn moved_to(self, low: [i32; 3]) -> Self {
        let high =
            [0, 1, 2].map(|a| low[a].saturating_add(self.high[a].saturating_sub(self.low[a])));
        Self { low, high }
    }

    pub(crate) fn intersects(self, other: Self) -> bool {
        (0..3).all(|a| self.low[a] <= other.high[a] && other.low[a] <= self.high[a])
    }

    pub(crate) fn positions(self) -> Vec<[i32; 3]> {
        let Self { low, high } = self;
        (low[2]..=high[2])
            .flat_map(|z| {
                (low[1]..=high[1]).flat_map(move |y| (low[0]..=high[0]).map(move |x| [x, y, z]))
            })
            .collect()
    }

    fn is_inside(self, at: [i32; 3]) -> bool {
        (0..3).all(|a| at[a] != self.low[a] && at[a] != self.high[a])
    }
}

/// How `/setblock` and `/fill` treat what is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockMode {
    /// Puts the block over anything.
    Replace,
    /// Only over air.
    Keep,
    /// Breaks what is there into its drops first.
    Destroy,
    /// The faces of the box, with air inside.
    Hollow,
    /// The faces of the box only.
    Outline,
    /// Puts the block without telling its neighbours.
    Strict,
}

impl BlockMode {
    /// The mode that the command names; `replace` when it names none.
    #[must_use]
    pub fn parse(word: Option<&str>) -> Self {
        match word {
            Some("keep") => Self::Keep,
            Some("destroy") => Self::Destroy,
            Some("hollow") => Self::Hollow,
            Some("outline") => Self::Outline,
            Some("strict") => Self::Strict,
            _ => Self::Replace,
        }
    }
}

/// Refuses a box of more blocks than `max_block_modifications` of `world`. `space` is what
/// vanilla's message calls the box.
pub(crate) fn check_size(
    ctx: &mut Ctx,
    world: WorldHandle,
    area: Area,
    space: &str,
) -> Result<(), Error> {
    let rule = ctx.game_rule(world, "max_block_modifications")?;
    let limit = rule.parse().unwrap_or(LIMIT);
    let size = area.size();
    if size > limit {
        return Err(Error::from(format!(
            "Too many blocks in the specified {space} (maximum {limit}, but specified {size})"
        )));
    }
    Ok(())
}

/// The ID with its namespace. A command gives a block as the player typed it, and the
/// instance asks for the namespace.
pub(crate) fn namespaced(id: &str) -> String {
    if id.split('[').next().is_some_and(|b| b.contains(':')) {
        String::from(id)
    } else {
        format!("minecraft:{id}")
    }
}

/// The block that the command writes.
///
/// # Errors
///
/// When there is no such block, or it comes with data, which is not taken yet.
fn state_of(ctx: &mut Ctx, block: &str) -> Result<BlockState, Error> {
    if block.contains('{') {
        return Err(Error::from(String::from("Block data is not supported yet")));
    }
    ctx.block_state(&namespaced(block))
        .map_err(|_| Error::from(format!("Unknown block type '{block}'")))
}

/// The name of a block state without its properties and `minecraft:`.
fn kind(name: &str) -> &str {
    let name = name.split('[').next().unwrap_or(name);
    name.strip_prefix("minecraft:").unwrap_or(name)
}

/// Writes `state` over the blocks of `area` as `mode` says, those of the kind `only` alone
/// when it is given, and says how many changed.
fn write(
    ctx: &mut Ctx,
    world: &str,
    area: Area,
    state: BlockState,
    mode: BlockMode,
    only: Option<&str>,
) -> Result<usize, Error> {
    let world = ctx.world(world)?;
    let air = ctx.block_state("minecraft:air")?;
    let positions = area.positions();
    let old = ctx.blocks(world, &positions)?;
    let mut changes = Vec::new();
    let mut count = 0;
    for (at, old) in positions.into_iter().zip(old) {
        let Some(old) = old else {
            return Err(Error::from(String::from("That position is not loaded")));
        };
        let skipped = (mode == BlockMode::Keep && old != air)
            || (mode == BlockMode::Outline && area.is_inside(at));
        if skipped {
            continue;
        }
        if let Some(only) = only
            && kind(&ctx.block_state_name(old)?) != kind(only)
        {
            continue;
        }
        let new = if mode == BlockMode::Hollow && area.is_inside(at) {
            air
        } else {
            state
        };
        let broken = mode == BlockMode::Destroy && old != air;
        if broken {
            ctx.break_naturally(world, at)?;
        }
        if new != old || broken {
            changes.push((at, new));
            count += 1;
        }
    }
    if !changes.is_empty() {
        ctx.set_blocks(world, &changes, mode != BlockMode::Strict)?;
    }
    Ok(count)
}

/// `/setblock` in the world `world`.
///
/// # Errors
///
/// When there is no such block, the position is not loaded or nothing changes, with
/// vanilla's message.
pub fn set_block(
    ctx: &mut Ctx,
    world: &str,
    at: [i32; 3],
    block: &str,
    mode: BlockMode,
) -> Result<Text, Error> {
    let state = state_of(ctx, block)?;
    if write(ctx, world, Area::new(at, at), state, mode, None)? == 0 {
        return Err(Error::from(String::from("Could not set the block")));
    }
    let [x, y, z] = at;
    Ok(text!("Changed the block at {x}, {y}, {z}"))
}

/// What `/fill` writes.
#[derive(Debug, Clone, Copy)]
pub struct Fill<'a> {
    /// The box.
    pub area: Area,
    /// The block, with any properties.
    pub block: &'a str,
    /// How it treats what is there.
    pub mode: BlockMode,
    /// The only kind of block to write over.
    pub only: Option<&'a str>,
}

/// `/fill` in the world `world`, and how many blocks it filled.
///
/// # Errors
///
/// When there is no such block, the box is too large or not loaded, or nothing changes,
/// with vanilla's message.
pub fn fill(ctx: &mut Ctx, world: &str, fill: Fill<'_>) -> Result<(usize, Text), Error> {
    let state = state_of(ctx, fill.block)?;
    let handle = ctx.world(world)?;
    check_size(ctx, handle, fill.area, "area")?;
    let count = write(ctx, world, fill.area, state, fill.mode, fill.only)?;
    if count == 0 {
        return Err(Error::from(String::from("No blocks were filled")));
    }
    Ok((count, text!("Successfully filled {count} block(s)")))
}
