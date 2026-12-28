//! What vanilla says of a hive, its bees and its honey. Nothing here asks the instance.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use orewyn::nbt::Tag;

/// The bees that a hive holds.
pub const ROOM: usize = 3;
/// The honey level of a full hive.
pub const FULL: u8 = 5;
/// The ticks that a bee with nectar stays inside.
pub const WITH_NECTAR: u32 = 2_400;
/// The ticks that a bee without nectar stays inside.
pub const WITHOUT_NECTAR: u32 = 600;
/// The ticks of a day in which bees stay in, from vanilla's `day` timeline.
const NIGHT: core::ops::Range<u64> = 12_542..23_460;

const BEES: &str = "bees";
const TICKS: &str = "ticks_in_hive";
const MIN_TICKS: &str = "min_ticks_in_hive";

/// A beehive or a bee nest, as its block state shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hive<'a> {
    block: &'a str,
    /// Which way its entrance faces.
    pub facing: &'a str,
    /// Its honey, 0 to [`FULL`].
    pub honey: u8,
}

impl<'a> Hive<'a> {
    /// The hive of a state name such as `minecraft:bee_nest[facing=north,honey_level=0]`;
    /// `None` for another block.
    #[must_use]
    pub fn parse(state: &'a str) -> Option<Self> {
        let (block, properties) = state.strip_suffix(']')?.split_once('[')?;
        if !matches!(block, "minecraft:beehive" | "minecraft:bee_nest") {
            return None;
        }
        let property = |name: &str| {
            let mut pairs = properties.split(',').filter_map(|p| p.split_once('='));
            pairs.find(|p| p.0 == name).map(|p| p.1)
        };
        Some(Self {
            block,
            facing: property("facing")?,
            honey: property("honey_level")?.parse().ok()?,
        })
    }

    /// The state name of this hive with `honey`.
    #[must_use]
    pub fn with_honey(&self, honey: u8) -> String {
        format!("{}[facing={},honey_level={honey}]", self.block, self.facing)
    }
}

/// The block before the entrance of a hive at `at` that faces `facing`.
#[must_use]
pub fn door([x, y, z]: [i32; 3], facing: &str) -> [i32; 3] {
    match facing {
        "south" => [x, y, z + 1],
        "west" => [x - 1, y, z],
        "east" => [x + 1, y, z],
        _ => [x, y, z - 1],
    }
}

/// Whether bees stay in their hive: it is night or it rains.
#[must_use]
pub fn stays_in(world_time: u64, raining: bool) -> bool {
    raining || NIGHT.contains(&(world_time % 24_000))
}

/// The honey after a bee brought its nectar: one level more, and in one tick of 100 two.
#[must_use]
pub fn honey_after(level: u8, tick: u64) -> u8 {
    if level >= FULL {
        return level;
    }
    let two = level + 1 < FULL && tick.is_multiple_of(100);
    level + if two { 2 } else { 1 }
}

/// A bee in a hive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bee {
    /// The ticks that it has been inside.
    pub ticks: u32,
    /// The ticks that it stays at least.
    pub min_ticks: u32,
    /// It went in with nectar.
    pub nectar: bool,
}

impl Bee {
    /// Whether it has been inside long enough to come out.
    #[must_use]
    pub const fn is_due(&self) -> bool {
        self.ticks > self.min_ticks
    }

    fn of(tag: &Tag) -> Self {
        let number = |key| {
            let value = tag.get(key).and_then(Tag::int).unwrap_or(0);
            u32::try_from(value).unwrap_or(0)
        };
        let nectar = tag.get("entity_data").and_then(|e| e.get("HasNectar"));
        Self {
            ticks: number(TICKS),
            min_ticks: number(MIN_TICKS),
            nectar: nectar.and_then(Tag::int) == Some(1),
        }
    }
}

/// The bees in the block entity `entity` of a hive, in their order.
#[must_use]
pub fn bees(entity: &Tag) -> Vec<Bee> {
    match entity.get(BEES) {
        Some(Tag::List(list)) => list.iter().map(Bee::of).collect(),
        _ => Vec::new(),
    }
}

/// Adds `ticks` to the time inside of each bee of the block entity `entity`.
pub fn advance(entity: &mut Tag, ticks: u32) {
    let Tag::Compound(entries) = entity else {
        return;
    };
    let list = entries.iter_mut().find(|(name, _)| name == BEES);
    let Some((_, Tag::List(list))) = list else {
        return;
    };
    for bee in list {
        let inside = Bee::of(bee).ticks.saturating_add(ticks);
        let Tag::Compound(bee) = bee else {
            continue;
        };
        bee.retain(|(name, _)| name != TICKS);
        let inside = Tag::Int(i32::try_from(inside).unwrap_or(i32::MAX));
        bee.push((TICKS.into(), inside));
    }
}

#[cfg(test)]
mod tests;
