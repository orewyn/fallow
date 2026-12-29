//! `/forceload`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

/// The most chunks that one command takes.
const MOST: u64 = 256;
/// The farthest block of a world.
const EDGE: i32 = 30_000_000;

/// The block columns from one corner to the other, both included.
#[derive(Debug, Clone, Copy)]
pub struct Columns {
    /// One corner, as block `x` and `z`.
    pub from: [i32; 2],
    /// The other corner.
    pub to: [i32; 2],
}

fn shown(c: ChunkPos) -> String {
    format!("[{}, {}]", c.x, c.z)
}

/// The corner chunks of the columns, when there are not too many.
fn corners(columns: Columns) -> Result<(ChunkPos, ChunkPos), Error> {
    let Columns { from, to } = columns;
    if from.iter().chain(&to).any(|v| *v < -EDGE || *v >= EDGE) {
        return Err(Error::new("That position is out of this world!"));
    }
    let low = ChunkPos {
        x: from[0].min(to[0]).div_euclid(16),
        z: from[1].min(to[1]).div_euclid(16),
    };
    let high = ChunkPos {
        x: from[0].max(to[0]).div_euclid(16),
        z: from[1].max(to[1]).div_euclid(16),
    };
    let count = (u64::from(high.x.abs_diff(low.x)) + 1) * (u64::from(high.z.abs_diff(low.z)) + 1);
    if count > MOST {
        return Err(Error::from(format!(
            "Too many chunks in the specified area (maximum {MOST}, but specified {count})"
        )));
    }
    Ok((low, high))
}

/// `/forceload add` with `add`, else `/forceload remove`, in the world `world`.
///
/// # Errors
///
/// When the area is too large or outside the world, or no chunk changed.
pub fn force_chunks(
    ctx: &mut Ctx,
    world: &str,
    columns: Columns,
    add: bool,
) -> Result<Text, Error> {
    let (low, high) = corners(columns)?;
    let handle = ctx.world(world)?;
    let forced = ctx.forced_chunks(handle)?;
    let mut changed = Vec::new();
    for x in low.x..=high.x {
        for z in low.z..=high.z {
            let chunk = ChunkPos { x, z };
            if forced.contains(&chunk) == add {
                continue;
            }
            if add {
                ctx.add_forced_chunk(handle, chunk)?;
            } else {
                ctx.remove_forced_chunk(handle, chunk)?;
            }
            changed.push(chunk);
        }
    }
    let (from, to) = (shown(low), shown(high));
    Ok(Text::plain(match (changed.as_slice(), add) {
        ([], true) => return Err(Error::new("No chunks were marked for force loading")),
        ([], false) => return Err(Error::new("No chunks were removed from force loading")),
        ([one], true) => format!("Marked chunk {} in {world} to be force loaded", shown(*one)),
        ([one], false) => format!(
            "Unmarked chunk {} in {world} for force loading",
            shown(*one)
        ),
        (all, true) => format!(
            "Marked {} chunks in {world} from {from} to {to} to be force loaded",
            all.len()
        ),
        (all, false) => format!(
            "Unmarked {} chunks in {world} from {from} to {to} for force loading",
            all.len()
        ),
    }))
}

/// `/forceload remove all`.
///
/// # Errors
///
/// When there is no such world.
pub fn release_all_chunks(ctx: &mut Ctx, world: &str) -> Result<Text, Error> {
    let handle = ctx.world(world)?;
    for chunk in ctx.forced_chunks(handle)? {
        ctx.remove_forced_chunk(handle, chunk)?;
    }
    Ok(Text::plain(format!(
        "Unmarked all force loaded chunks in {world}"
    )))
}

/// `/forceload query`: every force loaded chunk, or whether that of one column is.
///
/// # Errors
///
/// When the chunk of the column is not force loaded.
pub fn query_forced(ctx: &mut Ctx, world: &str, at: Option<[i32; 2]>) -> Result<Text, Error> {
    let handle = ctx.world(world)?;
    let forced = ctx.forced_chunks(handle)?;
    if let Some(at) = at {
        let chunk = corners(Columns { from: at, to: at })?.0;
        let is = |not: &str| {
            format!(
                "Chunk at {} in {world} is {not}marked for force loading",
                shown(chunk)
            )
        };
        return if forced.contains(&chunk) {
            Ok(Text::plain(is("")))
        } else {
            Err(Error::from(is("not ")))
        };
    }
    let forced: Vec<String> = forced.into_iter().map(shown).collect();
    Ok(Text::plain(match forced.as_slice() {
        [] => format!("No force loaded chunks were found in {world}"),
        [one] => format!("A force loaded chunk was found in {world} at: {one}"),
        all => format!(
            "{} force loaded chunks were found in {world} at: {}",
            all.len(),
            all.join(", ")
        ),
    }))
}
