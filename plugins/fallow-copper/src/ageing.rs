//! Copper ages: faster among older copper, not at all next to younger.
//! The rules are those of vanilla 26.4.1.

use alloc::format;

use orewyn::blocks::Level;
use orewyn::prelude::*;

use crate::hand::Turn;
use crate::world::{Cx, Names};

/// The copper blocks that age, without their age.
pub(crate) const FAMILIES: &[&str] = &[
    "copper_block",
    "cut_copper",
    "chiseled_copper",
    "cut_copper_slab",
    "cut_copper_stairs",
    "copper_door",
    "copper_trapdoor",
    "copper_bars",
    "copper_grate",
    "copper_bulb",
    "copper_lantern",
    "copper_chest",
    "copper_golem_statue",
    "lightning_rod",
    "copper_chain",
];

/// The age of a copper block that is not waxed, 0 to 3, and its family.
pub(crate) fn age_of(name: &str) -> Option<(u8, &'static str)> {
    let name = name.strip_prefix("minecraft:")?;
    let (age, rest) = [(1, "exposed_"), (2, "weathered_"), (3, "oxidized_")]
        .iter()
        .find_map(|(age, prefix)| Some((*age, name.strip_prefix(prefix)?)))
        .unwrap_or((0, name));
    // Aged full blocks are `exposed_copper`, not `exposed_copper_block`.
    let rest = if age > 0 && rest == "copper" {
        "copper_block"
    } else {
        rest
    };
    let family = FAMILIES.iter().find(|f| **f == rest)?;
    Some((age, family))
}

/// The block of a family at an age.
pub(crate) fn block_of(age: u8, family: &str) -> String {
    let prefix = ["", "exposed_", "weathered_", "oxidized_"];
    let prefix = prefix.get(usize::from(age)).copied().unwrap_or("");
    let family = if age > 0 && family == "copper_block" {
        "copper"
    } else {
        family
    };
    format!("minecraft:{prefix}{family}")
}

/// Offsets `pos` by the three steps.
const fn off(pos: BlockPos, dx: i32, dy: i32, dz: i32) -> BlockPos {
    BlockPos {
        x: pos.x.saturating_add(dx),
        y: pos.y.saturating_add(dy),
        z: pos.z.saturating_add(dz),
    }
}

/// Counts the copper around: none when some is younger, else how many are as old and older.
fn around(cx: &mut Cx<'_, '_>, age: u8) -> Option<(u16, u16)> {
    let (mut same, mut older) = (0, 0);
    for dx in -4_i32..=4 {
        let left = 4 - dx.abs();
        for dy in -left..=left {
            let rest = left - dy.abs();
            for dz in -rest..=rest {
                if (dx, dy, dz) == (0, 0, 0) {
                    continue;
                }
                let other = cx.name(off(cx.pos, dx, dy, dz));
                match age_of(other) {
                    Some((found, _)) if found < age => return None,
                    Some((found, _)) if found > age => older += 1,
                    Some(_) => same += 1,
                    None => {}
                }
            }
        }
    }
    Some((same, older))
}

/// Whether a random float is below `chance`.
fn chance(random: &mut Random, chance: f32) -> bool {
    const STEPS: u16 = 10_000;
    let at = u16::try_from(random.below(u64::from(STEPS))).unwrap_or(0);
    f32::from(at) / f32::from(STEPS) < chance
}

/// The ageing of the copper of one plugin.
#[derive(Default)]
pub struct Copper {
    names: Names,
    pub(crate) waiting: Vec<Turn>,
}

impl Copper {
    /// The random tick of a claimed block of copper.
    pub fn random_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, pos: BlockPos) {
        let mut random = level.random(pos);
        let mut cx = Cx {
            ctx,
            level,
            names: &mut self.names,
            pos,
        };
        if let Err(e) = age(&mut cx, &mut random) {
            cx.ctx.warn(format!("copper could not age: {e}"));
        }
    }
}

fn age(cx: &mut Cx<'_, '_>, random: &mut Random) -> Result<(), Error> {
    let pos = cx.pos;
    let Some((age, family)) = age_of(cx.name(pos)) else {
        return Ok(());
    };
    // A block can have changed since it was picked; the oldest does not age.
    if age >= 3 {
        return Ok(());
    }
    // The lower half of a door ages for both.
    let upper = cx.text(pos).is_some_and(|t| t.contains("half=upper"));
    if upper && family == "copper_door" {
        return Ok(());
    }
    if !chance(random, 0.056_888_89) {
        return Ok(());
    }
    let Some((same, older)) = around(cx, age) else {
        return Ok(());
    };
    let share = f32::from(older + 1) / f32::from(older + same + 1);
    let speed = if age == 0 { 0.75 } else { 1.0 };
    if !chance(random, share * share * speed) {
        return Ok(());
    }
    let block = block_of(age + 1, family);
    let above = off(pos, 0, 1, 0);
    let top = (family == "copper_door").then(|| cx.like(above, &block));
    if let Some(state) = cx.like(pos, &block) {
        cx.level.set(pos, state)?;
    }
    if let Some(state) = top.flatten() {
        cx.level.set(above, state)?;
    }
    Ok(())
}
