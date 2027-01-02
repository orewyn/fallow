//! A brush held on suspicious sand or gravel: ten strokes bring its item out, and a block that
//! is left alone settles back.

use alloc::collections::BTreeMap;
use alloc::format;

use orewyn::blocks::{BlockEntity, HeldUse, Level};
use orewyn::prelude::*;

use crate::dust::Dust;
use crate::unpack::Buried;

const BRUSH: &str = "minecraft:brush";
/// The ticks that one use of a brush lasts at most.
const USE_TICKS: u32 = 200;
/// A brush strokes on the fifth of every ten ticks of its use.
const STROKE: (u32, u32) = (10, 5);
/// The level event of a block that is brushed clean: its particles and sound.
const BRUSHED: i32 = 3008;
/// The ticks before a dropped item can be picked up.
const PICKUP_DELAY: u32 = 10;

/// The sand and the gravel that hide things, each with what is left of it.
const KINDS: [(&str, &str, &str); 2] = [
    (
        "minecraft:suspicious_sand",
        "minecraft:sand",
        "item.brush.brushing.sand",
    ),
    (
        "minecraft:suspicious_gravel",
        "minecraft:gravel",
        "item.brush.brushing.gravel",
    ),
];

/// A block that has strokes, with what a settling step writes back.
struct Dusted {
    dust: Dust,
    kind: &'static str,
    entity: Option<Buried>,
}

/// The suspicious blocks that were brushed and have not settled yet.
#[derive(Default)]
pub struct Archaeology {
    blocks: BTreeMap<(WorldHandle, BlockPos), Dusted>,
}

/// The state of the block `kind` with `dusted`.
fn state(ctx: &Ctx, kind: &str, dust: Dust) -> Result<BlockState, Error> {
    ctx.block_state(&format!("{kind}[dusted={}]", dust.dusted()))
}

/// Which of [`KINDS`] the state is.
fn kind_of(ctx: &Ctx, state: BlockState) -> Option<(&'static str, &'static str, &'static str)> {
    let name = ctx.block_state_name(state).ok()?;
    let name = name.split('[').next()?;
    KINDS.into_iter().find(|k| k.0 == name)
}

/// The position beside `at` on the side of number `side`, down, up, north, south, west, east.
fn beside(at: BlockPos, side: i32) -> BlockPos {
    let BlockPos { x, y, z } = at;
    let [x, y, z] = match side {
        0 => [x, y - 1, z],
        2 => [x, y, z - 1],
        3 => [x, y, z + 1],
        4 => [x - 1, y, z],
        5 => [x + 1, y, z],
        _ => [x, y + 1, z],
    };
    BlockPos::new(x, y, z)
}

impl Archaeology {
    /// The ticks that a use of `item` on a suspicious block lasts: 0 for what is no brush.
    #[must_use]
    pub fn hold(&self, item: &str) -> u32 {
        if item == BRUSH { USE_TICKS } else { 0 }
    }

    /// One tick of a brush held on the block at `at`. Returns the wear of the brush.
    pub fn held_use(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        held: HeldUse,
    ) -> u32 {
        if held.ticks % STROKE.0 != STROKE.1 {
            return 0;
        }
        match self.stroke(ctx, level, at, held) {
            Ok(wear) => wear,
            Err(e) => {
                ctx.warn(format!("a stroke of a brush failed: {}", e.message()));
                0
            }
        }
    }

    fn stroke(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        held: HeldUse,
    ) -> Result<u32, Error> {
        let Some(before) = level.get(at) else {
            return Ok(0);
        };
        let Some((kind, plain, sound)) = kind_of(ctx, before) else {
            return Ok(0);
        };
        let world = ctx.world_of(held.player)?;
        let middle = [at.x, at.y, at.z].map(|c| f64::from(c) + 0.5);
        let sound = Sound::new(sound).category(SoundCategory::Block);
        ctx.play_sound_at_except(world, &sound, middle, held.player)?;

        let tick = ctx.tick();
        let key = (world, at);
        let mut dusted = self
            .blocks
            .remove(&key)
            .filter(|d| d.kind == kind)
            .unwrap_or_else(|| Dusted {
                dust: Dust::default(),
                kind,
                entity: None,
            });
        if !dusted.dust.touch(tick) {
            self.blocks.insert(key, dusted);
            return Ok(0);
        }
        let mut entity = Buried::read(level, at)?;
        if let Some(entity) = &mut entity {
            entity.unpack(ctx, world, at, held.player)?;
            if entity.side().is_none() {
                entity.set_side(Some(held.face));
            }
        }
        if !dusted.dust.stroke(tick) {
            level.set(at, state(ctx, kind, dusted.dust)?)?;
            if let Some(entity) = &entity {
                level.set_block_entity(at, &entity.bytes())?;
            }
            dusted.entity = entity;
            self.blocks.insert(key, dusted);
            return Ok(0);
        }
        uncover(ctx, level, (world, at), entity.as_ref(), held.face)?;
        level.effect(at, BRUSHED, i32::try_from(before.0).unwrap_or_default())?;
        let plain = ctx.block_state(plain)?;
        level.set(at, plain)?;
        Ok(1)
    }

    /// The blocks that no brush has touched for a while lose strokes. Run it in each tick.
    pub fn tick(&mut self, ctx: &mut Ctx) {
        if self.blocks.is_empty() {
            return;
        }
        let tick = ctx.tick();
        let due: Vec<_> = self
            .blocks
            .iter_mut()
            .filter_map(|(key, d)| d.dust.settle(tick).then_some(*key))
            .collect();
        for key in due {
            let Some(mut dusted) = self.blocks.remove(&key) else {
                continue;
            };
            match settle(ctx, key, &mut dusted) {
                Ok(true) => {
                    self.blocks.insert(key, dusted);
                }
                Ok(false) => {}
                Err(e) => ctx.warn(format!("a block did not settle: {}", e.message())),
            }
        }
    }
}

/// Shows a step of a settling block. Returns whether it has more to go.
fn settle(
    ctx: &mut Ctx,
    (world, at): (WorldHandle, BlockPos),
    dusted: &mut Dusted,
) -> Result<bool, Error> {
    // A block that fell or broke took its strokes with it.
    let there = ctx.block(world, at)?.and_then(|s| kind_of(ctx, s));
    if there.is_none_or(|k| k.0 != dusted.kind) {
        return Ok(false);
    }
    let next = state(ctx, dusted.kind, dusted.dust)?;
    ctx.set_blocks(world, &[(at, next)], true)?;
    if !dusted.dust.is_clean() {
        return Ok(true);
    }
    if let Some(entity) = &mut dusted.entity {
        entity.set_side(None);
        let entity = BlockEntity {
            at,
            nbt: entity.bytes(),
        };
        ctx.set_block_entities(world, &[entity])?;
    }
    Ok(false)
}

/// Drops what the block held, in front of the side that was brushed first.
fn uncover(
    ctx: &mut Ctx,
    level: &Level<'_>,
    (world, at): (WorldHandle, BlockPos),
    entity: Option<&Buried>,
    face: u8,
) -> Result<(), Error> {
    let Some(entity) = entity else {
        return Ok(());
    };
    // Vanilla splits 10 to 30 off the stack.
    let most = u8::try_from(10 + level.random(at).below(21)).unwrap_or(u8::MAX);
    let Some(item) = entity.take(most) else {
        return Ok(());
    };
    let out = beside(at, entity.side().unwrap_or_else(|| face.into()));
    let position = [
        f64::from(out.x) + 0.5,
        f64::from(out.y) + 0.625,
        f64::from(out.z) + 0.5,
    ];
    ctx.spawn_item(world, position, [0.0; 3], &item, PICKUP_DELAY)
}
