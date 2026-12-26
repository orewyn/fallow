//! `Beardifier`: what the pieces of nearby structures add to the terrain density.

use crate::math::Float as _;
use crate::math::java;
use crate::sync::LazyLock;
use alloc::sync::Arc;
use alloc::vec::Vec;

use super::data::{Adaptation, Catalog};
use super::geom::BBox;
use super::jigsaw::Junction;
use super::world::Start;

/// The reach of a beard around a piece, in blocks.
const REACH: i32 = 12;
/// The side of the kernel.
const SIDE: usize = 24;

/// `BEARD_KERNEL`, indexed `z * 576 + x * 24 + y`.
static KERNEL: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let at = |i: usize| f64::from(java::count(i % SIDE) - REACH);
    let entry = |i: usize| {
        let (x, y, z) = (at(i / SIDE), at(i) + 0.5, at(i / (SIDE * SIDE)));
        let distance = x * x + y * y + z * z;
        java::d2f(core::f64::consts::E.powf(-distance / 16.0))
    };
    (0..SIDE * SIDE * SIDE).map(entry).collect()
});

/// `getBeardContribution` with the Y offset as height above ground, indexed as [`KERNEL`].
static THIN: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let at = |i: usize| java::count(i % SIDE) - REACH;
    let entry = |(i, w): (usize, &f32)| slope(at(i / SIDE), at(i / (SIDE * SIDE)), at(i)) * *w;
    KERNEL.iter().enumerate().map(entry).collect()
});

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

/// A piece with what [`Beardifier::sample`] needs of it for every block.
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

/// `Mth.fastInvSqrt`.
fn fast_inverse_sqrt(x: f64) -> f64 {
    let half = 0.5 * x;
    let bits = 6_910_469_410_427_058_090_i64 - (x.to_bits().cast_signed() >> 1);
    let guess = f64::from_bits(bits.cast_unsigned());
    guess * (1.5 - half * guess * guess)
}

fn bury(dx: f32, dy: f32, dz: f32) -> f32 {
    let distance = dx * dx + dy * dy + dz * dz;
    if distance >= 36.0 {
        0.0
    } else {
        1.0 - java::d2f(f64::from(distance).sqrt()) / 6.0
    }
}

/// The factor `getBeardContribution` puts on the kernel.
fn slope(dx: i32, dz: i32, to_ground: i32) -> f32 {
    let up = java::i2f(to_ground) + 0.5;
    let (fx, fz) = (java::i2f(dx), java::i2f(dz));
    let distance = fx * fx + up * up + fz * fz;
    -up * java::d2f(fast_inverse_sqrt(f64::from(distance / 2.0))) / 2.0
}

/// The place of an offset in [`KERNEL`], if it has one.
fn index(dx: i32, dy: i32, dz: i32) -> Option<usize> {
    let at = |d: i32| usize::try_from(d + REACH).ok().filter(|&i| i < SIDE);
    Some((at(dz)? * SIDE + at(dx)?) * SIDE + at(dy)?)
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

    /// `forStructuresInChunk`: the beard of the starts that reach chunk `(cx, cz)`.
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

    /// The value added to the density at a block.
    #[must_use]
    pub fn sample(&self, x: i32, y: i32, z: i32) -> f32 {
        let at = [x, y, z];
        if !self.live.contains(at) {
            return 0.0;
        }
        // The sum is never -0.0, so leaving out the zeros does not change it.
        let mut value = 0.0;
        for s in self.shapes.iter().filter(|s| s.reach.contains(at)) {
            value += s.value(at, self.kernel, self.thin);
        }
        let offset = |j: &Junction| index(x - j.x, y - j.ground_y, z - j.z);
        let near = self.junctions.iter().filter_map(offset);
        for v in near.filter_map(|i| self.thin.get(i)) {
            value += v * 0.4;
        }
        value
    }
}
