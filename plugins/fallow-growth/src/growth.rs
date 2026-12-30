//! The hooks of the blocks that grow, which replace Orewyn's own rules.

use alloc::sync::Arc;

use orewyn::blocks::Level;
use orewyn::chunks::ticks::TickRandom;
use orewyn::prelude::*;

use crate::rules::{self, Cx, Dice, Nest, Trees, Young, hatching_hour};
use fallow_blocks::{View, apply};
use fallow_world_gen::running::Data;
use fallow_world_gen::running::World;

/// Vanilla's rules of growing blocks. The data is read on the first call.
#[derive(Default)]
pub struct Growth {
    data: Option<(Data, Trees)>,
}

/// What a hook was asked for.
#[derive(Clone, Copy)]
enum Hook {
    Random,
    Scheduled,
    Shape,
    BoneMeal,
    /// A plugin asks for the whole tree.
    Tree,
    Placed,
    /// One chance in this many to break.
    Trampled(u32),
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
    ) {
        // Zombies go for eggs on purpose, and their landing breaks none.
        let zombie = matches!(who, HitTarget::Entity(mob) if ZOMBIES.contains(&mob.kind.as_str()));
        if !zombie && may_trample(ctx, level, who) {
            self.run(ctx, level, at, Hook::Trampled(3));
        }
    }

    /// One dose of bone meal; whether the block takes it.
    pub fn bone_meal(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> bool {
        self.run(ctx, level, at, Hook::BoneMeal)
    }

    /// The whole tree or huge mushroom of the block at once; whether one grew.
    pub fn grow_tree(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> bool {
        self.run(ctx, level, at, Hook::Tree)
    }

    fn run(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, hook: Hook) -> bool {
        if self.data.is_none() {
            match Data::load(|registry, tag| ctx.registry_tag(registry, tag).ok()) {
                Ok(mut data) => {
                    data.set_climates(&fallow_blocks::climates(ctx));
                    let trees = Trees(Arc::clone(&data.lib), biome_names(ctx));
                    self.data = Some((data, trees));
                }
                Err(e) => ctx.warn(format!("could not read the vanilla data: {e}")),
            }
        }
        let Some((data, trees)) = &self.data else {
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
        apply(ctx, level, reaction);
        for young in nest.young.take() {
            summon(ctx, level.world(), &young);
        }
        done
    }
}

/// Drops one `item` from the block at `at`, as vanilla's `popResource`.
fn spill(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, item: &str) {
    let world = level.world();
    let mut random = level.random(at);
    // A value from `-reach` to `reach`.
    let mut around = |reach: f64| {
        let step = u32::try_from(random.next_u64() % 1_000).unwrap_or(0);
        (f64::from(step) / 500.0 - 1.0) * reach
    };
    let middle = |of: i32, by: f64| f64::from(of) + 0.5 + by;
    let position = [
        middle(at.x, around(0.25)),
        // Half the height of an item lower.
        middle(at.y, around(0.25) - 0.125),
        middle(at.z, around(0.25)),
    ];
    let velocity = [around(0.1), 0.2, around(0.1)];
    if let Err(e) = ctx.spawn_item(world, position, velocity, &Item::new(item), 10) {
        ctx.warn(format!("could not drop the item: {e}"));
    }
}

/// The name of each biome by the host's IDs.
fn biome_names(ctx: &mut Ctx) -> Vec<String> {
    (0..)
        .map_while(|id| ctx.biome_name(BiomeId(id)).ok())
        .collect()
}

/// The mobs that are zombies to vanilla's eggs.
const ZOMBIES: [&str; 5] = [
    "drowned",
    "husk",
    "zombie",
    "zombie_villager",
    "zombified_piglin",
];

/// Whether what is on an egg breaks it: players do, turtles and bats never, and other mobs
/// only with the game rule `mob_griefing`.
fn may_trample(ctx: &mut Ctx, level: &Level<'_>, who: &HitTarget) -> bool {
    match who {
        HitTarget::Player(_) => true,
        HitTarget::Entity(mob) => {
            !matches!(mob.kind.as_str(), "bat" | "turtle")
                && ctx
                    .game_rule(level.world(), "mob_griefing")
                    .is_ok_and(|rule| rule == "true")
        }
    }
}

fn summon(ctx: &mut Ctx, world: WorldHandle, young: &Young) {
    if let Err(e) = ctx.summon(world, young.kind, young.at, young.yaw, Some(&young.data)) {
        ctx.warn(format!("a {} did not hatch: {e}", young.kind));
    }
}
