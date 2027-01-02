//! The effects that a suspicious stew holds, in its `suspicious_stew_effects`.

use orewyn::nbt::Tag;
use orewyn::prelude::*;

/// The ticks of an effect that states none.
const TICKS: i32 = 160;
/// The stack comes from a client, so only this many effects are read.
const MAX: usize = 32;

/// The effects of `stack` with their ticks; -1 never ends. None for another item.
pub(crate) fn effects(stack: &Item) -> impl Iterator<Item = (&str, i32)> {
    let list = match stack.get("minecraft:suspicious_stew_effects") {
        Some(Tag::List(list)) if stack.is("suspicious_stew") => list.as_slice(),
        _ => &[],
    };
    list.iter().take(MAX).filter_map(|entry| {
        let Tag::Compound(entry) = entry else {
            return None;
        };
        let Some(Tag::String(id)) = entry.get("id") else {
            return None;
        };
        let ticks = match entry.get("duration") {
            Some(&Tag::Int(ticks)) => ticks,
            _ => TICKS,
        };
        (ticks > 0 || ticks == -1).then_some((id.as_str(), ticks))
    })
}

/// The food points that the saturation effects of `stack` give, at a saturation modifier
/// of 1. Vanilla's saturation feeds one point on each of its ticks, and Orewyn only shows
/// the effect.
pub(crate) fn saturation(stack: &Item) -> u32 {
    effects(stack)
        .filter(|(id, _)| id.strip_prefix("minecraft:").unwrap_or(id) == "saturation")
        // A full bar takes 20, and -1 never ends.
        .map(|(_, ticks)| u32::try_from(ticks).unwrap_or(20).min(20))
        .sum()
}
