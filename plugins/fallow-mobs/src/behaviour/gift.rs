//! The gift of a tamed mob in the morning, as vanilla does: when its owner slept through the
//! night and it stayed near them, it leaves them something on 7 mornings in 10. A mind sees no
//! beds, so this reads the whole batch.
//!
//! `ponytail:` it need not walk to the bed and lie on it first. Upgrade path: a goal that goes
//! to where its owner sleeps.

use alloc::vec::Vec;

use orewyn::chunks::mobs::{MobBatch, MobSense};
use orewyn::chunks::ticks::TickRandom;

use crate::kinds::Kind;

/// How near a bed a player who got up from it stands.
const BY_BED: f64 = 3.0;
/// How near its owner a mob brings its gift.
const NEAR: f64 = 10.0;
/// The mornings in 10 on which it does.
const IN_TEN: u32 = 7;

fn within(a: [f64; 3], b: [f64; 3], range: f64) -> bool {
    let far: f64 = (0..3).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum();
    far <= range * range
}

fn brings(mob: &MobSense) -> bool {
    let gives =
        matches!(Kind::of(&mob.kind), Some(Kind::Walks(a)) if a.tamed_by.is_some_and(|t| t.gifts));
    gives && !mob.sitting && !mob.baby
}

/// The numbers of the mobs of `batch` that bring a gift now. `woken` holds the beds that a
/// player got up from in the morning. A bed with a player of the batch beside it is taken out,
/// so that each morning counts once. `salt` differs from morning to morning.
pub fn morning_gifts(batch: &MobBatch, woken: &mut Vec<[i32; 3]>, salt: u64) -> Vec<u64> {
    let mut givers = Vec::new();
    woken.retain(|&bed| {
        let bed = bed.map(|axis| f64::from(axis) + 0.5);
        let by_bed = |at| within(at, bed, BY_BED);
        if !batch.players.iter().any(|p| by_bed(p.feet)) {
            return true;
        }
        for mob in batch.mobs.iter().filter(|m| brings(m)) {
            let owner = mob.owner.filter(|&at| by_bed(at));
            if owner.is_some_and(|at| within(mob.feet, at, NEAR))
                && TickRandom::new(&[mob.seed, salt]).next_below(10) < IN_TEN
            {
                givers.push(mob.number);
            }
        }
        false
    });
    givers
}
