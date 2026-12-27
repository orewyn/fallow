//! The shapes of the End that vanilla builds both while it generates a world and in a running
//! one: the small island of end stone and the end gateway in its bedrock.
//!
//! Positions are relative to the origin of the shape.
#![no_std]
#![forbid(unsafe_code)]

/// The blocks of vanilla's feature `end_island`: discs of end stone that shrink downwards.
/// `next_int` draws a number from 0 up to, not including, its bound.
pub fn island(mut next_int: impl FnMut(i32) -> i32, mut stone: impl FnMut([i32; 3])) {
    // The radius in half blocks, which keeps vanilla's float arithmetic exact.
    let mut halves = 2 * (next_int(3) + 4);
    let mut dy = 0;
    while halves > 1 {
        let reach = (halves + 1) / 2;
        for dx in -reach..=reach {
            for dz in -reach..=reach {
                if 4 * (dx * dx + dz * dz) <= (halves + 2) * (halves + 2) {
                    stone([dx, dy, dz]);
                }
            }
        }
        halves -= 2 * next_int(2) + 1;
        dy -= 1;
    }
}

/// What the shape of a gateway has at a position.
// closed: vanilla's frame has these three blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatewayBlock {
    /// The gateway itself.
    Gateway,
    /// The frame around it.
    Bedrock,
    /// Cleared.
    Air,
}

/// Vanilla's feature `end_gateway`: a box of 3 by 5 by 3 blocks around the gateway.
pub fn gateway() -> impl Iterator<Item = ([i32; 3], GatewayBlock)> {
    (-1..=1).flat_map(|dz| {
        (-2..=2_i32)
            .flat_map(move |dy| (-1..=1).map(move |dx| ([dx, dy, dz], gateway_block(dx, dy, dz))))
    })
}

const fn gateway_block(dx: i32, dy: i32, dz: i32) -> GatewayBlock {
    let pillar = dx == 0 && dz == 0;
    if pillar && dy == 0 {
        GatewayBlock::Gateway
    } else if dy != 0 && (dx == 0 || dz == 0) && (dy.abs() < 2 || pillar) {
        GatewayBlock::Bedrock
    } else {
        GatewayBlock::Air
    }
}
