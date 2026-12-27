//! The call of a hurt mob to its kind, as vanilla does. A mind sees one mob only, so this
//! reads the whole batch before the minds choose.

use alloc::vec::Vec;

use orewyn::chunks::mobs::{MobBatch, MobSense};

use super::grudge::may_go_for;
use crate::kinds::Kind;

/// How far a hurt mob calls its kind, to the sides and up: its `follow_range`, and 10.
const CALL: [f64; 2] = [16.0, 10.0];

/// Whether `other` comes when `victim` calls: a calm one of its kind near it, and for a tamed
/// victim one of the same owner.
fn comes(victim: &MobSense, other: &MobSense) -> bool {
    let [side, height] = CALL;
    let far = |i: usize| (other.feet[i] - victim.feet[i]).abs();
    other.number != victim.number
        && other.kind == victim.kind
        && other.target.is_none()
        && other.hurt_by.is_none()
        && far(0) <= side
        && far(1) <= height
        && far(2) <= side
        && victim.owner.is_none_or(|owner| other.owner == Some(owner))
}

/// Tells the calm mobs near a hurt one that fights back who hit it, as if it had hit them.
pub fn call_packs(batch: &mut MobBatch) {
    let fights = |kind: &str| matches!(Kind::of(kind), Some(Kind::Walks(a)) if a.fights.is_some());
    let mut calls: Vec<(usize, u128)> = Vec::new();
    for victim in &batch.mobs {
        let Some(by) = victim.hurt_by.filter(|_| fights(&victim.kind)) else {
            continue;
        };
        if may_go_for(&batch.senses(victim), by) {
            let called = batch.mobs.iter().enumerate();
            calls.extend(
                called
                    .filter(|(_, m)| comes(victim, m))
                    .map(|(i, _)| (i, by)),
            );
        }
    }
    for (i, by) in calls {
        if let Some(mob) = batch.mobs.get_mut(i) {
            mob.hurt_by = Some(by);
        }
    }
}
