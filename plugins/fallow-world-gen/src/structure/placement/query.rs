//! `isStructureChunk`: whether a set may start in a chunk.

use super::{
    Grid, Placement, Spread, cell_offset, frequent_enough, potential_chunk, salted_random,
};
use crate::structure::data::Catalog;

/// Answers where sets may start, for one seed. `on_ring` says whether a chunk is a ring
/// position of a ring set, by set index.
pub struct PlacementQuery<'a> {
    /// The data.
    pub catalog: &'a Catalog,
    /// The world seed.
    pub seed: i64,
    /// Whether a chunk is a ring position of a set.
    pub on_ring: &'a dyn Fn(usize, (i32, i32)) -> bool,
}

impl PlacementQuery<'_> {
    /// `StructurePlacement.isStructureChunk` of set `set`.
    #[must_use]
    pub fn is_structure_chunk(&self, set: usize, chunk: (i32, i32)) -> bool {
        let Some(s) = self.catalog.sets.get(set) else {
            return false;
        };
        let p = &s.placement;
        let proposed = match &p.grid {
            Grid::RandomSpread {
                spacing,
                separation,
                spread,
            } => proposes(self.seed, p.salt, (*spacing, *separation, *spread), chunk),
            Grid::Rings { .. } => (self.on_ring)(set, chunk),
        };
        proposed && self.keeps(p, chunk)
    }

    /// What a proposed chunk still has to pass.
    fn keeps(&self, p: &Placement, chunk: (i32, i32)) -> bool {
        frequent_enough(p, self.seed, chunk) && !self.excluded(p, chunk)
    }

    /// Whether the other set of the exclusion zone starts within its range.
    fn excluded(&self, p: &Placement, (x, z): (i32, i32)) -> bool {
        let Some((other, range)) = &p.exclusion else {
            return false;
        };
        let Some(other) = self.catalog.set(other) else {
            return false;
        };
        let (xs, zs) = (x - range..=x + range, z - range..=z + range);
        let Some(zone) = self.catalog.sets.get(other).map(|s| &s.placement) else {
            return false;
        };
        let Grid::RandomSpread {
            spacing,
            separation,
            spread,
        } = zone.grid
        else {
            let mut xs = xs;
            return xs.any(|tx| {
                zs.clone()
                    .any(|tz| self.is_structure_chunk(other, (tx, tz)))
            });
        };
        // A cell proposes one chunk, so ask the cells that meet the square, not its chunks.
        let cell = |c: i32| c.div_euclid(spacing);
        (cell(x - range)..=cell(x + range)).any(|gx| {
            (cell(z - range)..=cell(z + range)).any(|gz| {
                let at = (gx * spacing, gz * spacing);
                let found =
                    potential_chunk(self.seed, zone.salt, (spacing, separation, spread), at);
                // The last test matters only if a chunk can leave its cell.
                xs.contains(&found.0)
                    && zs.contains(&found.1)
                    && (cell(found.0), cell(found.1)) == (gx, gz)
                    && self.keeps(zone, found)
            })
        })
    }
}

/// Whether [`potential_chunk`] of `(x, z)` is `(x, z)`, drawing no more than it takes.
fn proposes(
    seed: i64,
    salt: i32,
    (spacing, separation, spread): (i32, i32, Spread),
    (x, z): (i32, i32),
) -> bool {
    let (gx, gz) = (x.div_euclid(spacing), z.div_euclid(spacing));
    let (dx, dz) = (x - gx * spacing, z - gz * spacing);
    let limit = spacing - separation;
    // Every offset is below the limit (or 0 for a limit of 0), so the rest need no random.
    if dx >= limit.max(1) || dz >= limit.max(1) {
        return false;
    }
    let mut random = salted_random(seed, gx, gz, salt);
    cell_offset(&mut random, limit, spread) == dx && cell_offset(&mut random, limit, spread) == dz
}
