//! The hooks of the blocks that grow, which replace Orewyn's own rules.

use alloc::sync::Arc;

use orewyn::blocks::Level;
use orewyn::chunks::behaviour::Effect;
use orewyn::chunks::ticks::TickRandom;
use orewyn::prelude::*;

use crate::around::{biome_names, may_trample, mob_griefing, sound, spill, summon, trail};
use crate::rules::{self, Cx, Dice, Lander, Nest, Trees, hatching_hour};
use fallow_blocks::{View, apply};
use fallow_world_gen::running::Data;
use fallow_world_gen::running::World;

/// Vanilla's rules of growing blocks. The data is read on the first call.
#[derive(Default)]
pub struct Growth {
    pub(crate) data: Option<(Data, Trees, Vec<BiomeClimate>)>,
}

/// What a hook was asked for.
#[derive(Clone, Copy)]
enum Hook<'a> {
    Random,
    Scheduled,
    Shape,
    BoneMeal,
    /// A plugin asks for the whole tree.
    Tree,
    Placed,
    /// One chance in this many to break.
    Trampled(u32),
    /// What a player or a mob that fell on the block does to it.
    Landed(&'a Lander<'a>),
}

impl Growth {
    /// A random tick.
    pub fn random_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.run(ctx, level, at, Hook::Random);
    }

    /// A scheduled tick.
    pub fn scheduled_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.run(ctx, level, at, Hook::Scheduled);
    }

    /// A change beside the block.
    pub fn shape_changed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.run(ctx, level, at, Hook::Shape);
    }

    /// A block was set.
    pub fn placed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.run(ctx, level, at, Hook::Placed);
    }

    /// A player or a mob is on a block.
    pub fn stepped_on(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        who: &HitTarget,
        sneaking: bool,
    ) {
        if !sneaking && may_trample(ctx, level, who) {
            self.run(ctx, level, at, Hook::Trampled(100));
        }
    }

    /// A player or a mob landed on a block.
    pub fn fallen_on(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        who: &HitTarget,
        fallen: f64,
    ) {
        let mob = match who {
            HitTarget::Player(_) => None,
            HitTarget::Entity(mob) => Some(mob.kind.as_str()),
        };
        let lander = Lander {
            mob,
            griefing: mob.is_some() && mob_griefing(ctx, level),
            fallen,
        };
        self.run(ctx, level, at, Hook::Landed(&lander));
    }

    /// One dose of bone meal; whether the block takes it.
    pub fn bone_meal(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> bool {
        self.run(ctx, level, at, Hook::BoneMeal)
    }

    /// The whole tree or huge mushroom of the block at once; whether one grew.
    pub fn grow_tree(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> bool {
        self.run(ctx, level, at, Hook::Tree)
    }

    /// Reads the vanilla data, unless a call before did.
    pub(crate) fn read(&mut self, ctx: &mut Ctx) {
        if self.data.is_some() {
            return;
        }
        match Data::load(|registry, tag| ctx.registry_tag(registry, tag).ok()) {
            Ok(mut data) => {
                let climates = fallow_blocks::climates(ctx);
                data.set_climates(&climates);
                let trees = Trees(Arc::clone(&data.lib), biome_names(ctx));
                self.data = Some((data, trees, climates));
            }
            Err(e) => ctx.warn(format!("could not read the vanilla data: {e}")),
        }
    }

    fn run(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, hook: Hook<'_>) -> bool {
        self.read(ctx);
        let Some((data, trees, _)) = &self.data else {
            return false;
        };
        let Some(state) = level.get(at) else {
            return false;
        };
        let random = level.random(at).next_u64();
        let mut random = TickRandom::new(&[random]);
        let nest = Nest {
            // Only a random tick on a turtle egg asks the time.
            night: matches!(hook, Hook::Random)
                && data.registry.is_class(state.0, "TurtleEggBlock")
                && ctx.world_time(level.world()).is_ok_and(hatching_hour),
            ..Nest::default()
        };
        let view = View::new(ctx, level);
        let cx = Cx {
            w: World { data, view: &view },
            trees,
            nest: &nest,
            pos: [at.x, at.y, at.z],
            state: state.0,
        };
        let mut dice = Dice(&mut random);
        let reaction = match hook {
            Hook::BoneMeal => rules::bonemeal(cx, &mut dice),
            Hook::Tree => rules::tree_now(cx, &mut dice),
            Hook::Random => rules::rules(&cx.w, cx.state)
                .filter(|r| r.ticks(&cx.w, cx.state))
                .map(|r| r.random(cx, &mut dice)),
            Hook::Scheduled => rules::rules(&cx.w, cx.state).map(|r| r.scheduled(cx, &mut dice)),
            Hook::Shape => rules::rules(&cx.w, cx.state).map(|r| r.shaped(cx)),
            Hook::Placed => rules::rules(&cx.w, cx.state).map(|r| r.placed(cx, &mut dice)),
            Hook::Landed(lander) => {
                rules::rules(&cx.w, cx.state).map(|r| r.landed(cx, &mut dice, lander))
            }
            Hook::Trampled(chance) => {
                rules::rules(&cx.w, cx.state).map(|r| r.trampled(cx, &mut dice, chance))
            }
        };
        let Some(mut reaction) = reaction else {
            return false;
        };
        // A tree without room changes nothing, and its caller hears that.
        let done = !matches!(hook, Hook::Tree) || !reaction.changes.is_empty();
        for (pos, item) in core::mem::take(&mut reaction.spills) {
            spill(ctx, level, BlockPos::new(pos[0], pos[1], pos[2]), &item);
        }
        for (pos, effect) in &reaction.effects {
            if let Effect::Trail {
                target,
                color,
                ticks,
            } = *effect
            {
                trail(ctx, level.world(), *pos, target, (color, ticks));
            }
        }
        apply(ctx, level, reaction);
        for (pos, name) in nest.heard.take() {
            sound(ctx, level.world(), pos, name);
        }
        for young in nest.young.take() {
            summon(ctx, level.world(), &young);
        }
        done
    }
}
