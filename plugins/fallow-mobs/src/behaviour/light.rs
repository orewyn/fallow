//! Telling a mob that the light calms that it stands in it. A mind sees no light, so the plugin
//! reads it for the whole batch before the minds choose.

use alloc::string::ToString;
use alloc::vec::Vec;
use orewyn::chunks::Vec3;

use orewyn::chunks::mobs::{MobBatch, MobNear, MobSense, MobSenses};

use crate::kinds::Kind;

/// The entry of what is near a mob that stands in the light.
const LIT: &str = "lit";

fn calmed_by_light(mob: &MobSense) -> bool {
    matches!(Kind::of(&mob.kind), Some(Kind::Walks(a)) if a.hostile.is_some_and(|h| h.calm_in_light))
}

/// Marks each mob of `batch` that the light calms and that stands in it. `bright` says for each
/// place of a mob whether it is lit, in the order given; it is not asked when no mob of the
/// batch cares.
pub fn mark_lit(batch: &mut MobBatch, bright: impl FnOnce(&[Vec3]) -> Vec<bool>) {
    let calmed = batch.mobs.iter().filter(|m| calmed_by_light(m));
    let places: Vec<Vec3> = calmed.map(|m| m.feet).collect();
    if places.is_empty() {
        return;
    }
    let mut lit = bright(&places).into_iter();
    for mob in batch.mobs.iter_mut().filter(|m| calmed_by_light(m)) {
        if lit.next() == Some(true) {
            mob.near.push(MobNear {
                id: 0,
                kind: LIT.to_string(),
                feet: mob.feet,
                in_love: false,
            });
        }
    }
}

/// Whether the mob was marked as standing in the light.
pub(super) fn lit(senses: &MobSenses<'_>) -> bool {
    senses.near.iter().any(|m| m.kind == LIT)
}
