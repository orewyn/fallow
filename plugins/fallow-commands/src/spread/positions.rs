//! How vanilla pushes the positions of `/spreadplayers` apart. It knows nothing of the world.

use alloc::vec::Vec;

use orewyn::random::Random;

/// The square that the positions stay in.
#[derive(Debug, Clone, Copy)]
pub(super) struct Square {
    low: [f64; 2],
    high: [f64; 2],
}

impl Square {
    pub(super) fn around([x, z]: [f64; 2], range: f64) -> Self {
        Self {
            low: [x - range, z - range],
            high: [x + range, z + range],
        }
    }

    pub(super) fn random(&self, random: &mut Random) -> [f64; 2] {
        [0, 1].map(|i| self.low[i] + random.unit() * (self.high[i] - self.low[i]))
    }
}

pub(super) fn distance([ax, az]: [f64; 2], [bx, bz]: [f64; 2]) -> f64 {
    libm::hypot(bx - ax, bz - az)
}

/// What one pass over the positions found.
#[derive(Debug, Clone, Copy)]
pub(super) struct Pass {
    /// Whether a position had a neighbour too close or left the square.
    pub(super) moved: bool,
    /// The smallest distance between two positions, 0 for fewer than two.
    pub(super) closest: f64,
}

/// One pass of vanilla: each position moves away from the middle of its close neighbours.
pub(super) fn relax(
    positions: &mut [[f64; 2]],
    apart: f64,
    square: &Square,
    random: &mut Random,
) -> Pass {
    let mut moved = false;
    let mut closest = f64::from(f32::MAX);
    for i in 0..positions.len() {
        let at = positions[i];
        let mut near = 0.0;
        let mut toward = [0.0, 0.0];
        for (j, &other) in positions.iter().enumerate() {
            if i == j {
                continue;
            }
            let between = distance(at, other);
            closest = closest.min(between);
            if between < apart {
                near += 1.0;
                toward = [toward[0] + other[0] - at[0], toward[1] + other[1] - at[1]];
            }
        }
        let mut to = at;
        if near > 0.0 {
            let mean = [toward[0] / near, toward[1] / near];
            let length = distance([0.0, 0.0], mean);
            to = if length > 0.0 {
                [at[0] - mean[0] / length, at[1] - mean[1] / length]
            } else {
                square.random(random)
            };
            moved = true;
        }
        let inside = [0, 1].map(|k| to[k].max(square.low[k]).min(square.high[k]));
        moved |= distance(inside, to) > 0.0;
        positions[i] = inside;
    }
    if positions.len() < 2 {
        closest = 0.0;
    }
    Pass { moved, closest }
}

/// `count` positions at random in the square.
pub(super) fn scatter(count: usize, square: &Square, random: &mut Random) -> Vec<[f64; 2]> {
    (0..count).map(|_| square.random(random)).collect()
}

/// The average over the entities of the distance from their position to the nearest other one.
/// `taken` has the position of each entity.
pub(super) fn average_distance(positions: &[[f64; 2]], taken: &[usize]) -> f64 {
    if taken.len() < 2 {
        return 0.0;
    }
    let nearest = |of: usize| {
        positions
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != of)
            .map(|(_, &other)| distance(positions[of], other))
            .fold(f64::MAX, f64::min)
    };
    let mut sum = 0.0;
    let mut count = 0.0;
    for &of in taken {
        sum += nearest(of);
        count += 1.0;
    }
    sum / count
}
