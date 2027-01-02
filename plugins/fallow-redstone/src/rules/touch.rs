//! What players, projectiles and time do to a claimed block.

use orewyn::blocks::{Level, Strike, StrikeOutcome};
use orewyn::chunks::behaviour::{LiveBlocks, Pos};
use orewyn::prelude::*;

use super::Rules;

/// Ticks between two readings of the sky by a daylight detector.
const SKY_PERIOD: u64 = 20;

impl Rules {
    /// A random tick, which puts out lit redstone ore.
    pub fn random_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.run(ctx, level, |e, g| e.live.put_out(g, at.into()));
    }

    /// Someone who does not sneak is on the block, which lights redstone ore.
    pub fn stepped_on(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        sneaking: bool,
    ) {
        if !sneaking {
            self.run(ctx, level, |e, g| e.live.step_on(g, at.into()));
        }
    }

    /// A projectile hit the block.
    pub fn struck(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        strike: &Strike,
    ) -> StrikeOutcome {
        let [x, y, z] = [strike.point.x, strike.point.y, strike.point.z];
        let arrow = matches!(
            strike.projectile.as_str(),
            "arrow" | "spectral_arrow" | "trident"
        );
        let signal = self.run(ctx, level, |e, g| {
            e.live.projectile_hit(g, at.into(), [x, y, z], arrow)
        });
        signal
            .flatten()
            .map_or(StrikeOutcome::Nothing, StrikeOutcome::Signal)
    }

    /// The tick of a daylight detector, which reads the sky of a world that has one.
    pub fn block_entity_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        let world = level.world();
        let time = ctx.game_time(world).unwrap_or(0);
        if !time.is_multiple_of(SKY_PERIOD)
            || ctx
                .dimension(world)
                .is_ok_and(|d| d.ends_with("the_nether"))
        {
            return;
        }
        self.run(ctx, level, |e, g| e.live.tick(g, at.into()));
    }

    /// A player started to dig. Redstone ore glows when hit, which the plugin does in a call
    /// that it asks for, as the event holds no blocks.
    // ponytail: a hit that another plugin cancels after this one may still light it. Upgrade
    // path: a block hook for a hit (orewyn#4087).
    pub fn dig(&mut self, ctx: &mut Ctx, event: &PlayerDig) {
        let ore = event
            .block_id
            .as_deref()
            .is_some_and(|id| id.ends_with("redstone_ore"));
        // The block is what the client says, so the hand has to reach it.
        if event.stage != DigStage::Start
            || !ore
            || ctx.can_build(event.player, event.block) != Ok(true)
        {
            return;
        }
        if let Ok(world) = ctx.world_of(event.player)
            && let Err(e) = ctx.visit(world, event.block)
        {
            ctx.warn(alloc::format!("a hit did not light redstone ore: {e}"));
        }
    }

    /// The call that [`Self::dig`] asked for.
    pub fn visited(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.run(ctx, level, |e, g| e.live.attack(g, Pos::from(at)));
    }

    /// A player is about to break blocks with `tool`. Shears cut a tripwire without a signal.
    // ponytail: the event names no world. Upgrade path: the removal says what broke the block.
    pub fn breaking(&mut self, updates: &[BlockUpdate], tool: Option<&str>) {
        for update in updates {
            let at = Pos::from(update.block);
            if tool == Some("minecraft:shears") {
                self.sheared.insert(at);
            } else {
                self.sheared.remove(&at);
            }
        }
    }
}
