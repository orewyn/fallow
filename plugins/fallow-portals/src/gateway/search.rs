//! Where a new end gateway leads, as vanilla's `TheEndGatewayBlockEntity` finds it: out along
//! the line from the middle of the End, to end stone on the outer islands or to an island
//! that is made there.
//!
//! The search reads chunk copies only. It stops at the first chunk that it does not have, so
//! the caller loads that chunk and runs it again.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec;
use alloc::vec::Vec;

use fallow_random::Lcg48;

/// The blocks of the End go from 0 to this height.
pub(super) const HEIGHT: i32 = 256;
/// How far out vanilla starts to look.
const DISTANCE: f64 = 1024.0;
/// How many chunks vanilla steps inward and then outward.
const STEPS: u32 = 16;
/// The lowest end stone that a traveller is sent to.
const LOWEST: i32 = 30;
/// The height of an island that is made.
const ISLAND: i32 = 75;
/// How far above its ground the gateway back stands.
const ABOVE: i32 = 10;

/// What the search has to know of a block.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Cell {
    pub(super) air: bool,
    /// Whether its collision box is a whole block.
    pub(super) full: bool,
    pub(super) end_stone: bool,
}

/// A copy of the blocks of one chunk.
pub(super) struct Chunk {
    cells: Vec<Cell>,
    /// The highest whole block of each column, or 0.
    tops: [i32; 256],
    empty: bool,
}

impl Chunk {
    pub(super) fn new() -> Self {
        let air = Cell {
            air: true,
            ..Cell::default()
        };
        Self {
            cells: vec![air; (16 * 16 * HEIGHT).unsigned_abs() as usize],
            tops: [0; 256],
            empty: true,
        }
    }

    /// Sets the block at a position in the chunk; `y` is that of the world.
    pub(super) fn set(&mut self, [x, y, z]: [i32; 3], cell: Cell) {
        if let Some(slot) = self.cells.get_mut(index(x, y, z)) {
            *slot = cell;
            self.empty &= cell.air;
        }
        if cell.full
            && let Some(top) = self.tops.get_mut(index(x, 0, z))
        {
            *top = y.max(*top);
        }
    }

    /// The highest whole block of the column, or 0.
    fn top(&self, x: i32, z: i32) -> i32 {
        self.tops.get(index(x, 0, z)).copied().unwrap_or_default()
    }

    fn get(&self, x: i32, y: i32, z: i32) -> Cell {
        let out = Cell {
            air: true,
            ..Cell::default()
        };
        if !(0..HEIGHT).contains(&y) {
            return out;
        }
        self.cells.get(index(x, y, z)).copied().unwrap_or(out)
    }
}

fn index(x: i32, y: i32, z: i32) -> usize {
    ((y * 16 + (z & 15)) * 16 + (x & 15)).unsigned_abs() as usize
}

/// The chunks that were read, by chunk position.
pub(super) type Chunks = BTreeMap<[i32; 2], Chunk>;

/// The chunk that the search needs next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Missing(pub(super) [i32; 2]);

/// Where a gateway leads.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Exit {
    /// Where the gateway back stands.
    pub(super) gateway: [i32; 3],
    /// The end stone of the island to make, empty when there is ground already.
    pub(super) island: Vec<[i32; 3]>,
}

/// The exit of the gateway at `origin`.
pub(super) fn search(chunks: &Chunks, origin: [i32; 3]) -> Result<Exit, Missing> {
    let far = far_out(chunks, origin)?;
    let chunk = [floor(far[0] / 16.0), floor(far[1] / 16.0)];
    let mut island = BTreeSet::new();
    let ground = if let Some(ground) = stone_near_middle(chunks, chunk)? {
        ground
    } else {
        let at = [floor(far[0] + 0.5), ISLAND, floor(far[1] + 0.5)];
        let mut random = Lcg48::new(packed(at));
        fallow_end::island(
            |bound| random.int_below(bound),
            |[dx, dy, dz]| {
                island.insert([at[0] + dx, at[1] + dy, at[2] + dz]);
            },
        );
        at
    };
    let [x, y, z] = highest_block(chunks, &island, ground)?;
    Ok(Exit {
        gateway: [x, y + ABOVE, z],
        island: island.into_iter().collect(),
    })
}

fn chunk_at(chunks: &Chunks, at: [i32; 2]) -> Result<&Chunk, Missing> {
    chunks.get(&at).ok_or(Missing(at))
}

/// The point on the line through `origin` where the outer islands begin, or the farthest that
/// vanilla looks at.
fn far_out(chunks: &Chunks, [x, _, z]: [i32; 3]) -> Result<[f64; 2], Missing> {
    let (x, z) = (f64::from(x), f64::from(z));
    let length = libm::sqrt(x * x + z * z);
    let way = if length < 1.0e-5 {
        [0.0, 0.0]
    } else {
        [x / length, z / length]
    };
    let empty =
        |[x, z]: [f64; 2]| chunk_at(chunks, [floor(x / 16.0), floor(z / 16.0)]).map(|c| c.empty);
    let mut point = way.map(|w| w * DISTANCE);
    for (inward, step) in [(true, -16.0), (false, 16.0)] {
        let mut left = STEPS;
        while empty(point)? != inward && left > 0 {
            left -= 1;
            point = [point[0] + way[0] * step, point[1] + way[1] * step];
        }
    }
    Ok(point)
}

/// The end stone of a chunk with room above it that is nearest to `0 0 0`.
fn stone_near_middle(chunks: &Chunks, [cx, cz]: [i32; 2]) -> Result<Option<[i32; 3]>, Missing> {
    let chunk = chunk_at(chunks, [cx, cz])?;
    // Stone is a whole block, so none is above the highest one.
    let end = chunk.tops.iter().max().map_or(0, |&top| top + 1);
    // In vanilla's order, so that the first of two that are as near wins.
    let all = (0..16).flat_map(|z| {
        (LOWEST..end).flat_map(move |y| (0..16).map(move |x| [cx * 16 + x, y, cz * 16 + z]))
    });
    Ok(all
        .filter(|&[x, y, z]| {
            chunk.get(x, y, z).end_stone
                && !chunk.get(x, y + 1, z).full
                && !chunk.get(x, y + 2, z).full
        })
        .min_by_key(|&at| {
            // Twice the way from the middle of the block, to stay whole.
            at.map(|v| i64::from(2 * v + 1).pow(2)).iter().sum::<i64>()
        }))
}

/// The highest whole block within 16 blocks of `around`, or `around` itself.
fn highest_block(
    chunks: &Chunks,
    island: &BTreeSet<[i32; 3]>,
    around: [i32; 3],
) -> Result<[i32; 3], Missing> {
    let mut made = BTreeMap::new();
    for &[x, y, z] in island {
        let top = made.entry([x, z]).or_insert(y);
        *top = y.max(*top);
    }
    let mut best: Option<[i32; 3]> = None;
    for dx in -16..=16 {
        for dz in -16..=16 {
            let (x, z) = (around[0] + dx, around[2] + dz);
            let chunk = chunk_at(chunks, [x >> 4, z >> 4])?;
            let top = chunk.top(x, z).max(made.get(&[x, z]).copied().unwrap_or(0));
            // The first of the highest ones, and nothing at the bottom of the world.
            if top > best.map_or(0, |[_, y, _]| y) {
                best = Some([x, top, z]);
            }
        }
    }
    Ok(best.unwrap_or(around))
}

/// Vanilla's `BlockPos.asLong`, which seeds the shape of an island.
fn packed([x, y, z]: [i32; 3]) -> i64 {
    ((i64::from(x) & 0x3FF_FFFF) << 38)
        | ((i64::from(z) & 0x3FF_FFFF) << 12)
        | (i64::from(y) & 0xFFF)
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "positions are far inside the range of i32"
)]
fn floor(v: f64) -> i32 {
    libm::floor(v) as i32
}

#[cfg(test)]
mod tests;
