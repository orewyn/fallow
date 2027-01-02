//! Cauldrons: what a click with an item does to each, as vanilla's `CauldronInteractions`.

mod hand;
mod wash;

use alloc::format;

use fallow_nearby::hear;
use orewyn::blocks::{BlockUse, ItemCost};
use orewyn::prelude::*;

use hand::Held;
pub(crate) use hand::held;
pub(crate) use wash::water_potion;

const WATER: &str = "minecraft:water_cauldron";
const SNOW: &str = "minecraft:powder_snow_cauldron";

/// What a cauldron holds, and how much of it: 3 is full.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Content {
    Empty,
    Water(u8),
    Lava,
    Snow(u8),
}

impl Content {
    fn of(ctx: &Ctx, state: BlockState) -> Result<Option<Self>, Error> {
        Ok(match crate::block_name(ctx, state)?.as_str() {
            "minecraft:cauldron" => Some(Self::Empty),
            "minecraft:lava_cauldron" => Some(Self::Lava),
            WATER => Some(Self::Water(level(ctx, WATER, state)?)),
            SNOW => Some(Self::Snow(level(ctx, SNOW, state)?)),
            _ => None,
        })
    }

    fn state(self, ctx: &Ctx) -> Result<BlockState, Error> {
        let (block, level) = match self {
            Self::Empty => ("minecraft:cauldron", None),
            Self::Lava => ("minecraft:lava_cauldron", None),
            Self::Water(level) => (WATER, Some(level)),
            Self::Snow(level) => (SNOW, Some(level)),
        };
        let state = ctx.block_state(block)?;
        level.map_or(Ok(state), |l| {
            ctx.with_property(state, "level", &format!("{l}"))
        })
    }

    /// One level of water less.
    const fn lower(level: u8) -> Self {
        if level > 1 {
            Self::Water(level - 1)
        } else {
            Self::Empty
        }
    }
}

/// The level of the cauldron `state` of `block`.
fn level(ctx: &Ctx, block: &str, state: BlockState) -> Result<u8, Error> {
    let default = ctx.block_state(block)?;
    for level in 2..=3 {
        if ctx.with_property(default, "level", &format!("{level}"))? == state {
            return Ok(level);
        }
    }
    Ok(1)
}

/// What a click leaves in the cauldron and of the item, what is counted and what is heard.
struct Outcome {
    next: Content,
    held: Held,
    statistic: &'static str,
    sound: Option<&'static str>,
}

/// An item that pours what it holds into any cauldron.
fn poured(item: &str) -> Option<Outcome> {
    let (next, sound) = match item {
        "minecraft:water_bucket" => (Content::Water(3), "item.bucket.empty"),
        "minecraft:lava_bucket" => (Content::Lava, "item.bucket.empty_lava"),
        "minecraft:powder_snow_bucket" => (Content::Snow(3), "item.bucket.empty_powder_snow"),
        _ => return None,
    };
    Some(Outcome {
        next,
        held: Held::Becomes("minecraft:bucket"),
        statistic: "minecraft:fill_cauldron",
        sound: Some(sound),
    })
}

/// An item that takes what a cauldron holds.
fn taken(item: &str, content: Content) -> Option<Outcome> {
    let (next, held, sound) = match (item, content) {
        ("minecraft:bucket", Content::Water(3)) => (
            Content::Empty,
            Held::Becomes("minecraft:water_bucket"),
            "item.bucket.fill",
        ),
        ("minecraft:bucket", Content::Lava) => (
            Content::Empty,
            Held::Becomes("minecraft:lava_bucket"),
            "item.bucket.fill_lava",
        ),
        ("minecraft:bucket", Content::Snow(3)) => (
            Content::Empty,
            Held::Becomes("minecraft:powder_snow_bucket"),
            "item.bucket.fill_powder_snow",
        ),
        ("minecraft:glass_bottle", Content::Water(level)) => {
            (Content::lower(level), Held::WaterBottle, "item.bottle.fill")
        }
        _ => return None,
    };
    Some(Outcome {
        next,
        held,
        statistic: "minecraft:use_cauldron",
        sound: Some(sound),
    })
}

/// A water bottle that goes in, or an item that is washed.
fn with_stack(
    ctx: &Ctx,
    item: &str,
    content: Content,
    stack: &Item,
) -> Result<Option<Outcome>, Error> {
    let next = match content {
        Content::Empty if water_potion(item, stack) => Content::Water(1),
        Content::Water(level @ 1..=2) if water_potion(item, stack) => Content::Water(level + 1),
        Content::Water(level) => {
            return Ok(
                wash::washed(ctx, item, stack)?.map(|(clean, statistic)| Outcome {
                    next: Content::lower(level),
                    held: Held::Washed(clean),
                    statistic,
                    sound: None,
                }),
            );
        }
        _ => return Ok(None),
    };
    Ok(Some(Outcome {
        next,
        held: Held::Becomes("minecraft:glass_bottle"),
        statistic: "minecraft:use_cauldron",
        sound: Some("item.bottle.empty"),
    }))
}

fn outcome(
    ctx: &Ctx,
    used: &BlockUse,
    item: &str,
    content: Content,
) -> Result<Option<Outcome>, Error> {
    if let Some(outcome) = poured(item).or_else(|| taken(item, content)) {
        return Ok(Some(outcome));
    }
    match held(ctx, used.player, used.hand)? {
        Some(stack) => with_stack(ctx, item, content, &stack),
        None => Ok(None),
    }
}

/// What a click with `item` (empty for an empty hand) does to the cauldron at `at`, and what it
/// costs the item. `None` for a block that is no cauldron, or an item that does nothing to it.
///
/// # Errors
///
/// When the host refuses a read or a change.
pub fn use_cauldron(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
    used: &BlockUse,
    item: &str,
) -> Result<Option<ItemCost>, Error> {
    let Some(state) = ctx.block(world, at)? else {
        return Ok(None);
    };
    let Some(content) = Content::of(ctx, state)? else {
        return Ok(None);
    };
    let Some(outcome) = outcome(ctx, used, item, content)? else {
        return Ok(None);
    };
    // Vanilla takes the click and does nothing under water.
    let pours = matches!(outcome.held, Held::Becomes("minecraft:bucket"));
    let dry = matches!(outcome.next, Content::Lava | Content::Snow(_));
    if pours && dry && under_water(ctx, world, at)? {
        return Ok(Some(ItemCost::Keep));
    }
    let next = outcome.next.state(ctx)?;
    ctx.set_blocks(world, &[(at, next)], true)?;
    ctx.add_statistic(used.player, StatKind::Custom, outcome.statistic, 1)?;
    if let Some(name) = outcome.sound {
        let centre = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
        let sound = Sound::new(name)
            .category(SoundCategory::Block)
            .seed(ctx.tick().cast_signed());
        hear(ctx, world, centre.into(), &sound)?;
    }
    outcome.held.pay(ctx, used, item).map(Some)
}

fn under_water(ctx: &mut Ctx, world: WorldHandle, at: BlockPos) -> Result<bool, Error> {
    let above = BlockPos::new(at.x, at.y + 1, at.z);
    let Some(state) = ctx.block(world, above)? else {
        return Ok(false);
    };
    // Water, or a block that holds it.
    Ok(ctx.block_properties(state)?.liquid && crate::block_name(ctx, state)? != "minecraft:lava")
}
