//! The lengths of the leashes of happy ghasts, and the four springs by which one carries, as
//! vanilla's `Leashable` pulls them: each joins a corner of what hangs to the same corner of
//! the ghast, and pulls once it is longer than the slack.

use alloc::collections::BTreeSet;

use orewyn::entities::{Leash, LeashEnd};
use orewyn::prelude::*;

use super::{GHAST, GHAST_ELASTIC, GHAST_SNAP, SIMULATED, SNAP, four};

/// The corners of the four leashes, as shares of the width and height of each end.
const CORNERS: [[f64; 3]; 4] = [
    [-0.5, 0.5, 0.5],
    [-0.5, 0.5, -0.5],
    [0.5, 0.5, -0.5],
    [0.5, 0.5, 0.5],
];
/// The length of a spring before it pulls.
const SLACK: f64 = 6.0;
/// The most velocity that the instance takes on an axis.
const FASTEST: f64 = 3.9;

/// Where the corner of one end is in the world.
fn corner(end: &LeashEnd, [x, y, z]: [f64; 3]) -> [f64; 3] {
    let turn = -f64::from(end.yaw).to_radians();
    let (sin, cos) = (libm::sin(turn), libm::cos(turn));
    let (x, z) = (x * f64::from(end.width), z * f64::from(end.width));
    let turned = [
        x * cos + z * sin,
        y * f64::from(end.height),
        z * cos - x * sin,
    ];
    let feet = [end.position.x, end.position.y, end.position.z];
    core::array::from_fn(|a| feet[a] + turned[a])
}

/// The speed that the four leashes add to what hangs, if any of them pulls.
fn spring(leash: &Leash) -> Option<[f64; 3]> {
    let (held, holder) = (&leash.held, &leash.holder);
    let moves = |v: Vec3| [v.x, v.y, v.z];
    let (own, theirs) = (moves(held.velocity), moves(holder.velocity));
    let mut force = [0.0; 3];
    let mut pulls = false;
    for at in CORNERS {
        let (from, to) = (corner(held, at), corner(holder, at));
        let gap: [f64; 3] = core::array::from_fn(|a| to[a] - from[a]);
        let length = libm::sqrt(gap.iter().map(|d| d * d).sum());
        if length < SLACK {
            continue;
        }
        let stretch = gap.map(|d| d / length * (length - SLACK));
        // One that already moves along is pulled less.
        let along = (0..3).map(|a| own[a] * stretch[a]).sum::<f64>() >= 0.0;
        let share = if along { 0.3 } else { 1.0 } / 4.0;
        force = core::array::from_fn(|a| force[a] + stretch[a] * share);
        pulls = true;
    }
    let give = [0.8, 0.2, 0.8];
    pulls.then(|| core::array::from_fn(|a| force[a] * give[a] + (theirs[a] - own[a]) * 0.11))
}

/// Gives the leashes near the players what happy ghasts change of them.
pub(super) fn pull(ctx: &mut Ctx) -> Result<(), Error> {
    let players = ctx.players()?;
    // The client of a player who steers moves their vehicle.
    let mut steered = BTreeSet::new();
    for player in &players {
        if let Some(ride) = ctx.riding(player.handle)?
            && ride.steering
        {
            steered.insert(ride.uuid.0);
        }
    }
    let mut done = BTreeSet::new();
    for player in &players {
        for leash in ctx.leashes_near(player.world, player.position, SIMULATED)? {
            let (held, holder) = (&leash.held, &leash.holder);
            if !done.insert(held.uuid.0) {
                continue;
            }
            if held.kind == GHAST {
                let elastic = Some(GHAST_ELASTIC);
                ctx.set_leash_lengths_any(held.uuid, holder.uuid, GHAST_SNAP, elastic)?;
            } else if holder.kind == GHAST && four(&held.kind) {
                ctx.set_leash_lengths_any(held.uuid, holder.uuid, SNAP, None)?;
                if !steered.contains(&held.uuid.0)
                    && let Some(add) = spring(&leash)
                {
                    let v = held.velocity;
                    let next = Vec3::new(v.x + add[0], v.y + add[1], v.z + add[2]);
                    let keep = |v: f64| v.clamp(-FASTEST, FASTEST);
                    let next = Vec3::new(keep(next.x), keep(next.y), keep(next.z));
                    ctx.push_any(held.uuid, next)?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use orewyn::Uuid;

    use super::*;

    fn end(y: f64, width: f32, height: f32) -> LeashEnd {
        LeashEnd {
            uuid: Uuid(0),
            kind: String::new(),
            position: Vec3::new(0.0, y, 0.0),
            velocity: Vec3::new(0.0, 0.0, 0.0),
            yaw: 0.0,
            width,
            height,
        }
    }

    fn boat_under_a_ghast(ghast: f64) -> Leash {
        Leash {
            held: end(0.0, 1.375, 0.5625),
            holder: end(ghast, 4.0, 4.0),
        }
    }

    #[test]
    fn the_springs_lift_what_hangs_below_the_slack() {
        let [x, y, z] = spring(&boat_under_a_ghast(10.0)).unwrap_or_default();
        assert!(y > 0.0, "{y}");
        // The four corners pull alike to each side.
        assert!(x.abs() < 1e-9 && z.abs() < 1e-9, "{x} {z}");
    }

    #[test]
    fn a_slack_leash_pulls_nothing() {
        assert_eq!(spring(&boat_under_a_ghast(1.0)), None);
    }
}
