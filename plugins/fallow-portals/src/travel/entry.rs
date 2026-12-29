//! Where a traveller appears in the portal at the other end: at the same place across and up as
//! it stood in the portal that it left.

/// The half width and the height of a standing player.
const HALF_WIDTH: f64 = 0.3;
const HEIGHT: f64 = 1.8;
/// The most blocks of a portal across or up.
const MOST: i32 = 21;

/// How a player stood in the portal that it left.
#[derive(Debug, Clone, Copy)]
pub(super) struct Entry {
    pub(super) axis_x: bool,
    /// The part of the free width and height at which it stood, 0 to 1.
    across: f64,
    up: f64,
    /// How far in front of the middle of the portal.
    forward: f64,
}

/// The portal around one of its blocks: the lowest corner, and the size.
struct Rectangle {
    corner: [i32; 3],
    axis_x: bool,
    width: i32,
    height: i32,
}

/// `portal` says whether the portal block at a position spans the x axis, `None` where there
/// is no portal block.
// ponytail: the column and row through `block`, which is the whole of a portal that a frame
// holds. Upgrade path: vanilla's largest rectangle, for irregular portal blocks of plugins.
fn rectangle(
    portal: &mut impl FnMut([i32; 3]) -> Option<bool>,
    block: [i32; 3],
) -> Option<Rectangle> {
    let axis_x = portal(block)?;
    let step: [i32; 3] = if axis_x { [1, 0, 0] } else { [0, 0, 1] };
    let mut run = |from: [i32; 3], [dx, dy, dz]: [i32; 3]| {
        let same = (1..MOST).take_while(|i| {
            portal([from[0] + dx * i, from[1] + dy * i, from[2] + dz * i]) == Some(axis_x)
        });
        i32::try_from(same.count()).unwrap_or_default()
    };
    let down = run(block, [0, -1, 0]);
    let back = run(block, step.map(|v| -v));
    let corner = [
        block[0] - step[0] * back,
        block[1] - down,
        block[2] - step[2] * back,
    ];
    Some(Rectangle {
        corner,
        axis_x,
        width: 1 + run(corner, step),
        height: 1 + run(corner, [0, 1, 0]),
    })
}

/// The share of the free space at which `offset` is, `middle` when there is none.
fn share(offset: f64, free: f64, middle: f64) -> f64 {
    if free > 0.0 {
        (offset / free).clamp(0.0, 1.0)
    } else {
        middle
    }
}

impl Entry {
    /// How a player at `at` stands in the portal of `block`.
    pub(super) fn new(
        portal: &mut impl FnMut([i32; 3]) -> Option<bool>,
        block: [i32; 3],
        at: [f64; 3],
    ) -> Option<Self> {
        let r = rectangle(portal, block)?;
        let [x, y, z] = r.corner.map(f64::from);
        let (across, low, forward, side) = if r.axis_x {
            (at[0], x, at[2], z)
        } else {
            (at[2], z, at[0], x)
        };
        Some(Self {
            axis_x: r.axis_x,
            across: share(
                across - low - HALF_WIDTH,
                f64::from(r.width) - 2.0 * HALF_WIDTH,
                0.5,
            ),
            up: share(at[1] - y, f64::from(r.height) - HEIGHT, 0.0),
            forward: forward - side - 0.5,
        })
    }

    /// The position in the portal of `block`, and how far the player turns to leave it.
    pub(super) fn exit(
        &self,
        portal: &mut impl FnMut([i32; 3]) -> Option<bool>,
        block: [i32; 3],
    ) -> Option<([f64; 3], f32)> {
        let r = rectangle(portal, block)?;
        let across = HALF_WIDTH + (f64::from(r.width) - 2.0 * HALF_WIDTH) * self.across;
        let up = (f64::from(r.height) - HEIGHT) * self.up;
        let forward = 0.5 + self.forward;
        let [x, y, z] = r.corner.map(f64::from);
        let position = if r.axis_x {
            [x + across, y + up, z + forward]
        } else {
            [x + forward, y + up, z + across]
        };
        let turn = if r.axis_x == self.axis_x { 0.0 } else { 90.0 };
        Some((position, turn))
    }
}
