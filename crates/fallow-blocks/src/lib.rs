//! What the parts that claim blocks share: the running world as vanilla's rules read it, over
//! the public SDK, and what they answer.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::format;
use core::cell::RefCell;

use orewyn::blocks::{Cause, Level};
use orewyn::chunks::behaviour::{BlockView, Effect, Pos};
use orewyn::chunks::game_rules::{
    FIRE_SPREAD_RADIUS_AROUND_PLAYER, GameRules, RuleValue, SPREAD_VINES,
};
use orewyn::chunks::ticks::{self, Change, Reaction};
use orewyn::prelude::*;

/// The block that ticks and the blocks around it, as a `BlockView`.
pub struct View<'a, 'l> {
    world: WorldHandle,
    io: RefCell<(&'a mut Ctx, &'a mut Level<'l>)>,
}

const fn place([x, y, z]: Pos) -> BlockPos {
    BlockPos::new(x, y, z)
}

impl<'a, 'l> View<'a, 'l> {
    /// The view of the world of `level`.
    pub fn new(ctx: &'a mut Ctx, level: &'a mut Level<'l>) -> Self {
        Self {
            world: level.world(),
            io: RefCell::new((ctx, level)),
        }
    }

    fn ctx<T>(&self, ask: impl FnOnce(&mut Ctx) -> T) -> T {
        ask(self.io.borrow_mut().0)
    }
}

impl BlockView for View<'_, '_> {
    fn state(&self, pos: Pos) -> Option<u32> {
        self.io.borrow_mut().1.get(place(pos)).map(|s| s.0)
    }

    fn light(&self, pos: Pos) -> Option<(u8, u8)> {
        let found = self.ctx(|ctx| ctx.light(self.world, &[pos])).ok()?;
        found.first().copied().flatten().map(|l| (l.sky, l.block))
    }

    fn sky_darken(&self) -> u8 {
        let time = self.ctx(|ctx| ctx.world_time(self.world)).unwrap_or(0);
        // ponytail: day or night only, without dusk, dawn and weather. Upgrade path: the
        // darkening that Orewyn applies.
        if (12_769..23_216).contains(&(time % 24_000)) {
            11
        } else {
            0
        }
    }

    fn eyeblossom_open(&self) -> Option<bool> {
        let dimension = self.ctx(|ctx| ctx.dimension(self.world)).ok()?;
        // ponytail: vanilla's dimensions without a day, by name. Upgrade path: the timelines
        // of the dimension type.
        if dimension.ends_with("the_nether") || dimension.ends_with("the_end") {
            return None;
        }
        let time = self.ctx(|ctx| ctx.world_time(self.world)).ok()?;
        // Vanilla's `eyeblossom_open` of the day timeline: from dusk until just before sunrise.
        Some((12_600..23_401).contains(&(time % 24_000)))
    }

    fn motion_surface(&self, x: i32, z: i32) -> Option<i32> {
        self.ctx(|ctx| ctx.height(self.world, HeightKind::MotionBlocking, [x, 0, z]))
            .ok()?
    }

    fn biome(&self, pos: Pos) -> Option<u32> {
        let found = self.ctx(|ctx| ctx.biomes(self.world, &[pos])).ok()?;
        found.first().copied().flatten().map(|b| b.0)
    }

    fn raining(&self) -> bool {
        let weather = self.ctx(|ctx| ctx.weather(self.world));
        weather.is_ok_and(|w| w.name() != "clear")
    }

    fn ultrawarm(&self) -> bool {
        let dimension = self.ctx(|ctx| ctx.dimension(self.world));
        dimension.is_ok_and(|d| d.ends_with("the_nether"))
    }

    fn game_rules(&self) -> GameRules {
        let mut rules = GameRules::default();
        let vines = SPREAD_VINES.rule();
        let fire = FIRE_SPREAD_RADIUS_AROUND_PLAYER.rule();
        for rule in [vines, fire] {
            let value = self.ctx(|ctx| ctx.game_rule(self.world, rule.id()));
            let value = value.ok().and_then(|v| RuleValue::parse(rule, &v).ok());
            if let Some(value) = value {
                let _ = rules.set(rule, value);
            }
        }
        rules
    }
}

/// The climate of each biome by the host's IDs, which data packs that add biomes shift;
/// empty where the host names none.
pub fn climates(ctx: &mut Ctx) -> Vec<BiomeClimate> {
    (0..)
        .map_while(|id| ctx.biome_climate(BiomeId(id)).ok())
        .collect()
}

/// Does what a rule answered. A change and a decay name their cause, so the host raises the
/// `orewyn:block/*` event of it, which a plugin can cancel.
pub fn apply(ctx: &mut Ctx, level: &mut Level<'_>, reaction: Reaction) {
    for (pos, state) in reaction.blocks {
        report(ctx, level.set(place(pos), BlockState(state)));
    }
    for change in reaction.changes {
        make(ctx, level, change);
    }
    for pos in reaction.breaks {
        report(ctx, level.destroy(place(pos)));
    }
    for pos in reaction.decays {
        // A decay takes the block with its drops, whatever state is given.
        let at = place(pos);
        let gone = [(at, BlockState(0))];
        report(ctx, level.change(Cause::Decay, at, &gone).map(drop));
    }
    for (pos, delay, priority) in reaction.ticks {
        report(ctx, level.schedule(place(pos), delay, priority as i32 - 3));
    }
    for (pos, effect) in reaction.effects {
        if let Effect::Level { event, data } = effect {
            report(ctx, level.effect(place(pos), event, data));
        }
    }
}

/// Makes the blocks of one change, all or none.
fn make(ctx: &mut Ctx, level: &mut Level<'_>, change: Change) {
    let blocks = change.blocks.into_iter();
    let blocks = blocks.map(|(pos, state)| (place(pos), BlockState(state)));
    let cause = match change.cause {
        ticks::Cause::Grow => Cause::Grow,
        ticks::Cause::Spread => Cause::Spread,
        ticks::Cause::Burn => Cause::Burn,
        ticks::Cause::Ignite => Cause::Ignite,
        ticks::Cause::Fade => Cause::Fade,
        ticks::Cause::Form => Cause::Form,
        ticks::Cause::Decay => Cause::Decay,
        // The SDK has no such cause for a plugin.
        ticks::Cause::Flow | ticks::Cause::Piston(..) | ticks::Cause::Explosion(_) => {
            for (at, state) in blocks {
                report(ctx, level.set(at, state));
            }
            return;
        }
    };
    let blocks: Vec<_> = blocks.collect();
    let from = place(change.from);
    report(ctx, level.change(cause, from, &blocks).map(drop));
}

fn report(ctx: &mut Ctx, done: Result<(), Error>) {
    if let Err(e) = done {
        ctx.warn(format!("a rule could not change the world: {e}"));
    }
}
