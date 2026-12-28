//! `Beardifier`: what the pieces of nearby structures add to the terrain density.

mod kernel;
#[cfg(test)]
mod tests;

use self::kernel::{KERNEL, REACH, THIN, bury, index, slope};

use crate::math::java;
use crate::volume::Volume;
use alloc::sync::Arc;
use alloc::vec::Vec;

use super::data::{Adaptation, Catalog};
use super::geom::BBox;
use super::jigsaw::Junction;
use super::world::Start;

/// A piece that shapes the terrain.
#[derive(Clone, Copy, Debug)]
pub struct Rigid {
    /// The box.
    pub bbox: BBox,
    /// How it shapes.
    pub adaptation: Adaptation,
    /// The height of the ground above the box's floor.
    pub ground_level_delta: i32,
}

/// The blocks of a column that are summed at once.
const RUN: usize = 16;

/// A piece with what [`Beardifier::add_to`] needs of it for every block.
#[derive(Debug)]
struct Shape {
    rigid: Rigid,
    /// The height of its ground.
    ground: i32,
    /// The blocks where it can add anything but zero.
    reach: BBox,
}

impl Shape {
    fn new(rigid: Rigid) -> Self {
        let b = rigid.bbox;
        let ground = b.min[1] + rigid.ground_level_delta;
        // How far out in X and Z, and the lowest and highest block, with a value.
        let (side, low, high) = match rigid.adaptation {
            Adaptation::None => (0, ground, ground),
            Adaptation::Bury => (5, ground - 11, ground + 11),
            Adaptation::BeardThin => (11, ground - 12, ground + 11),
            Adaptation::BeardBox => (11, ground - 11, b.max[1] + 11),
            Adaptation::Encapsulate => (11, b.min[1] - 11, b.max[1] + 11),
        };
        let reach = BBox {
            min: [b.min[0] - side, low, b.min[2] - side],
            max: [b.max[0] + side, high, b.max[2] + side],
        };
        Self {
            rigid,
            ground,
            reach,
        }
    }

    /// What the piece adds at a block inside its reach.
    fn value(&self, [x, y, z]: [i32; 3], kernel: &[f32], thin: &[f32]) -> f32 {
        let b = &self.rigid.bbox;
        let dx = 0.max((b.min[0] - x).max(x - b.max[0]));
        let dz = 0.max((b.min[2] - z).max(z - b.max[2]));
        let to_ground = y - self.ground;
        match self.rigid.adaptation {
            Adaptation::None => 0.0,
            Adaptation::Bury => bury(java::i2f(dx), java::i2f(to_ground) / 2.0, java::i2f(dz)),
            Adaptation::BeardThin => index(dx, to_ground, dz)
                .and_then(|i| thin.get(i))
                .map_or(0.0, |v| v * 0.8),
            Adaptation::BeardBox => {
                let dy = 0.max((self.ground - y).max(y - b.max[1]));
                index(dx, dy, dz)
                    .and_then(|i| kernel.get(i))
                    .map_or(0.0, |w| slope(dx, dz, to_ground) * w * 0.8)
            }
            Adaptation::Encapsulate => {
                let dy = 0.max((b.min[1] - y).max(y - b.max[1]));
                let half = |d| java::i2f(d) / 2.0;
                bury(half(dx), half(dy), half(dz)) * 0.8
            }
        }
    }
}

/// The beard of one chunk.
#[derive(Debug)]
pub struct Beardifier {
    shapes: Vec<Shape>,
    junctions: Vec<Junction>,
    /// The blocks outside of which the value is zero.
    live: BBox,
    kernel: &'static [f32],
    thin: &'static [f32],
}

impl Beardifier {
    /// A beard over these pieces and junctions; `None` for none.
    #[must_use]
    pub fn new(rigids: Vec<Rigid>, junctions: Vec<Junction>) -> Option<Self> {
        Self::over(rigids.into_iter().map(Shape::new).collect(), junctions)
    }

    fn over(mut shapes: Vec<Shape>, junctions: Vec<Junction>) -> Option<Self> {
        let point = |j: &Junction| {
            let at = [j.x, j.ground_y, j.z];
            BBox { min: at, max: at }
        };
        // Vanilla adds nothing outside this box, whatever a piece would.
        let affected = shapes
            .iter()
            .map(|s| s.rigid.bbox)
            .chain(junctions.iter().map(point))
            .reduce(BBox::union)?
            .inflated(2 * REACH);
        shapes.retain_mut(|s| {
            let r = &mut s.reach;
            r.min = [0, 1, 2].map(|a| r.min[a].max(affected.min[a]));
            r.max = [0, 1, 2].map(|a| r.max[a].min(affected.max[a]));
            s.rigid.adaptation != Adaptation::None && (0..3).all(|a| r.min[a] <= r.max[a])
        });
        let around = junctions.iter().map(|j| point(j).inflated(REACH));
        let reaches = shapes.iter().map(|s| s.reach).chain(around);
        let live = reaches.reduce(BBox::union).unwrap_or(affected);
        Some(Self {
            shapes,
            junctions,
            live,
            kernel: &KERNEL,
            thin: &THIN,
        })
    }

    /// The beard of the starts that reach chunk `(cx, cz)`.
    #[must_use]
    pub fn for_chunk(
        catalog: &Catalog,
        starts: &[Arc<Start>],
        (cx, cz): (i32, i32),
    ) -> Option<Self> {
        let (x, z) = (cx * 16, cz * 16);
        let near = |v: i32, low: i32| v > low - REACH && v < low + 15 + REACH;
        let (mut shapes, mut junctions) = (Vec::new(), Vec::new());
        for start in starts {
            let adaptation = catalog
                .structures
                .get(start.structure)
                .map_or(Adaptation::None, |s| s.adaptation);
            if adaptation == Adaptation::None {
                continue;
            }
            for piece in &start.pieces {
                let bbox = piece.bounding_box();
                if !bbox.meets_chunk(cx, cz, REACH) {
                    continue;
                }
                // A coded piece is beard enough: rigid, with its floor as the ground.
                let jigsaw = piece.as_jigsaw();
                if jigsaw.is_none_or(|p| p.element.rigid) {
                    shapes.push(Shape::new(Rigid {
                        bbox,
                        adaptation,
                        ground_level_delta: jigsaw.map_or(0, |p| p.ground_level_delta),
                    }));
                }
                junctions.extend(
                    jigsaw
                        .into_iter()
                        .flat_map(|p| &p.junctions)
                        .filter(|j| near(j.x, x) && near(j.z, z)),
                );
            }
        }
        Self::over(shapes, junctions)
    }

    /// Adds the beard to `values`, the densities of the blocks of `volume`, in its order
    /// of `x`, then `z`, then `y`.
    pub fn add_to(&self, volume: &Volume, values: &mut [f32]) {
        let mut columns = values.chunks_exact_mut(volume.size_y.max(1));
        for x in 0..volume.size_x {
            for z in 0..volume.size_z {
                let Some(column) = columns.next() else {
                    return;
                };
                for (run, part) in column.chunks_mut(RUN).enumerate() {
                    let low = volume.block_y(run * RUN);
                    let at = [volume.block_x(x), low, volume.block_z(z)];
                    self.add_run(at, volume.step_y, part);
                }
            }
        }
    }

    /// [`Self::add_to`] for at most [`RUN`] blocks of one column, from `(x, low, z)` up
    /// with `step` between them. What does not change along the column is looked at once.
    fn add_run(&self, [x, low, z]: [i32; 3], step: i32, values: &mut [f32]) {
        let top = low + (java::count(values.len()) - 1) * step;
        let meets = |b: &BBox| {
            (b.min[0]..=b.max[0]).contains(&x)
                && (b.min[2]..=b.max[2]).contains(&z)
                && b.min[1] <= top
                && b.max[1] >= low
        };
        if !meets(&self.live) {
            return;
        }
        let heights = || (0..values.len()).map(|i| low + java::count(i) * step);
        // The sum is never -0.0, so leaving out the zeros does not change it.
        let mut sums = [0.0_f32; RUN];
        for s in self.shapes.iter().filter(|s| meets(&s.reach)) {
            for (y, sum) in heights().zip(&mut sums) {
                if (s.reach.min[1]..=s.reach.max[1]).contains(&y) {
                    *sum += s.value([x, y, z], self.kernel, self.thin);
                }
            }
        }
        for j in &self.junctions {
            let (dx, dz) = (x - j.x, z - j.z);
            let beside = |d: i32| (-REACH..REACH).contains(&d);
            if !beside(dx) || !beside(dz) {
                continue;
            }
            for (y, sum) in heights().zip(&mut sums) {
                if let Some(v) = index(dx, y - j.ground_y, dz).and_then(|i| self.thin.get(i)) {
                    *sum += v * 0.4;
                }
            }
        }
        for (value, sum) in values.iter_mut().zip(sums) {
            *value += sum;
        }
    }
}
