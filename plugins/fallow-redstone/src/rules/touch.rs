//! What players, projectiles and time do to a claimed block.

use orewyn::blocks::{BlockUse, Level, Strike, StrikeOutcome};
use orewyn::chunks::behaviour::{Click, LiveBlocks, Pos};
use orewyn::prelude::*;

use super::Rules;
use crate::ground::side;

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

    /// A player used the block with `item` in the hand. Counts what they did with a note
    /// block or a bell.
    pub fn use_block(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        used: BlockUse,
        item: &str,
    ) -> bool {
        let click = Click {
            face: side(used.face),
            height: used.cursor[1],
            // A head goes on top of a note block instead of tuning it.
            head: item.ends_with("_head") || item.ends_with("_skull"),
            ..Click::looking(0.0)
        };
        let stat = level.get(at).and_then(|state| {
            let name = self.engine.as_ref()?.blocks.block_name(state.0)?;
            match name {
                "minecraft:note_block" => Some("minecraft:tune_noteblock"),
                "minecraft:bell" => Some("minecraft:bell_ring"),
                _ => None,
            }
        });
        let taken = self.run(ctx, level, |e, g| e.live.use_block(g, at.into(), click));
        let taken = taken.unwrap_or(false);
        if let Some(stat) = stat.filter(|_| taken) {
            // Fails only where no plugin keeps statistics.
            let _ = ctx.add_statistic(used.player, StatKind::Custom, stat, 1);
        }
        taken
    }

    /// A block event of the block is due: a note plays or a bell swings.
    pub fn block_event(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        id: u8,
        param: u8,
    ) {
        self.run(ctx, level, |e, g| {
            if e.live.block_event(g, at.into(), id, param).is_some() {
                g.show_event(at.into(), id, param);
            }
        });
    }
}
