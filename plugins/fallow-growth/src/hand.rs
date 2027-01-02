//! What a hand does to a growing plant: it picks the berries of a bush and of cave vines, and
//! shears stop the growth of the tip of kelp and of a vine.

use alloc::collections::BTreeSet;

use orewyn::blocks::{BlockUse, ItemCost, Level};
use orewyn::prelude::*;

const BUSH: &str = "minecraft:sweet_berry_bush";
/// The tips that shears stop, which the manifest also names for the event.
const TIPS: [&str; 4] = [
    "minecraft:kelp",
    "minecraft:cave_vines",
    "minecraft:twisting_vines",
    "minecraft:weeping_vines",
];
/// The age at which a tip grows no further.
const GROWN: &str = "25";

/// The shears that cut in the next tick, as a decide handler changes nothing.
#[derive(Default)]
pub struct Shears {
    cut: BTreeSet<(WorldHandle, [i32; 3])>,
}

impl Shears {
    /// Takes a use of shears on a tip that still grows, and returns what it costs them. Give it
    /// `orewyn:player/use-item-on-block` and run [`Self::tick`] in each tick.
    pub fn use_item_on_block(
        &mut self,
        ctx: &mut Ctx,
        event: &PlayerUseItemOnBlock,
    ) -> Option<ItemCost> {
        if event.item != "minecraft:shears" || !TIPS.contains(&event.block_id.as_str()) {
            return None;
        }
        let at = event.block;
        match ctx.world_of(event.player).and_then(|world| {
            let grows = growing_tip(ctx, world, at)?.is_some();
            Ok(grows.then_some(world))
        }) {
            // A second click before the cut costs nothing.
            Ok(Some(world)) => self
                .cut
                .insert((world, [at.x, at.y, at.z]))
                .then_some(ItemCost::Damage(1)),
            Ok(None) => None,
            Err(e) => {
                ctx.warn(format!("could not read the plant that shears cut: {e}"));
                None
            }
        }
    }

    /// Makes the cuts.
    pub fn tick(&mut self, ctx: &mut Ctx) {
        for (world, [x, y, z]) in core::mem::take(&mut self.cut) {
            if let Err(e) = stop(ctx, world, BlockPos::new(x, y, z)) {
                ctx.warn(format!("could not cut a plant: {e}"));
            }
        }
    }
}

/// The state of the block at `at`, if it is a tip that still grows.
fn growing_tip(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
) -> Result<Option<BlockState>, Error> {
    let Some(state) = ctx.block(world, at)? else {
        return Ok(None);
    };
    let name = ctx.block_state_name(state)?;
    let tip = TIPS.contains(&block(&name)) && property(&name, "age") != Some(GROWN);
    Ok(tip.then_some(state))
}

fn stop(ctx: &mut Ctx, world: WorldHandle, at: BlockPos) -> Result<(), Error> {
    let Some(state) = growing_tip(ctx, world, at)? else {
        return Ok(());
    };
    let grown = ctx.with_property(state, "age", GROWN)?;
    ctx.set_blocks(world, &[(at, grown)], true)?;
    play(ctx, world, at, "block.growing_plant.crop", 1.0)
}

/// What a right click on a sweet berry bush or cave vines does: the berries drop. Returns what
/// it costs the hand, or `None` where there is nothing to pick, and where bone meal is for the
/// bush. Give it the clicks on the blocks that your manifest claims for `use`.
///
/// # Errors
///
/// When the host refuses a read or a change.
pub fn pick(
    ctx: &mut Ctx,
    level: &Level<'_>,
    at: BlockPos,
    used: &BlockUse,
    item: &str,
) -> Result<Option<ItemCost>, Error> {
    // Only the main hand picks, as vanilla's `useWithoutItem`.
    if used.hand != Hand::Main {
        return Ok(None);
    }
    let world = level.world();
    let Some(state) = ctx.block(world, at)? else {
        return Ok(None);
    };
    let name = ctx.block_state_name(state)?;
    let (table, key, picked) = if block(&name) == BUSH {
        let age = property(&name, "age");
        if !matches!(age, Some("2" | "3")) || (age == Some("2") && item == "minecraft:bone_meal") {
            return Ok(None);
        }
        ("minecraft:harvest/sweet_berry_bush", "age", "1")
    } else if property(&name, "berries") == Some("true") {
        ("minecraft:harvest/cave_vine", "berries", "false")
    } else {
        return Ok(None);
    };
    let bare = ctx.with_property(state, key, picked)?;
    let pitch = 0.8 + pitch_roll(level, at) * 0.4;
    drop_loot(ctx, world, at, table, state)?;
    ctx.set_blocks(world, &[(at, bare)], true)?;
    let sound = if key == "age" {
        "block.sweet_berry_bush.pick_berries"
    } else {
        "block.cave_vines.pick_berries"
    };
    play(ctx, world, at, sound, pitch)?;
    Ok(Some(ItemCost::Keep))
}

/// Drops what `table` gives for the plant, unless `block_drops` is off.
fn drop_loot(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
    table: &str,
    state: BlockState,
) -> Result<(), Error> {
    if ctx.game_rule(world, "block_drops")? != "true" {
        return Ok(());
    }
    let middle = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
    let context = LootContext {
        at: Some(middle.into()),
        block: Some(state),
        ..LootContext::default()
    };
    for stack in ctx.roll_loot_with(world, table, &context)? {
        ctx.spawn_item(world, middle, [0.0, 0.2, 0.0], &stack, 10)?;
    }
    Ok(())
}

#[expect(clippy::cast_possible_truncation, reason = "from 0 to 1")]
fn pitch_roll(level: &Level<'_>, at: BlockPos) -> f32 {
    level.random(at).unit() as f32
}

fn play(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
    name: &str,
    pitch: f32,
) -> Result<(), Error> {
    let sound = Sound::new(name).category(SoundCategory::Block).pitch(pitch);
    let centre = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
    ctx.play_sound_at(world, &sound, centre)
}

/// The block of a state name, without its properties.
fn block(name: &str) -> &str {
    name.split('[').next().unwrap_or_default()
}

/// The value of `key` in a state name such as `minecraft:kelp[age=3]`.
fn property<'a>(name: &'a str, key: &str) -> Option<&'a str> {
    let (_, properties) = name.split_once('[')?;
    properties
        .trim_end_matches(']')
        .split(',')
        .find_map(|p| p.split_once('=').filter(|(k, _)| *k == key))
        .map(|(_, value)| value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_name_has_its_block_and_properties() {
        let name = "minecraft:cave_vines[age=3,berries=true]";
        assert_eq!(block(name), "minecraft:cave_vines");
        assert_eq!(property(name, "berries"), Some("true"));
        assert_eq!(property(name, "age"), Some("3"));
        assert_eq!(property("minecraft:kelp_plant", "age"), None);
    }
}
