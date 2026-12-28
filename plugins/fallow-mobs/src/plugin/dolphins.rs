//! The calls on the instance that the dolphins of `fallow:mobs` need.

use alloc::format;

use fallow_mobs::divers::{DRY_DAMAGE, Divers, TREASURE};
use orewyn::chunks::mobs::MobBatch;
use orewyn::mobs::block_of;
use orewyn::prelude::*;

/// The ticks of Dolphin's Grace that one word of a dolphin gives.
const GRACE: i32 = 100;
/// The placement cells that a search goes in each direction, as vanilla's dolphin.
const RADIUS: u32 = 50;

type Dolphins = Divers<WorldHandle>;

fn hyphenless(uuid: u128) -> String {
    format!("{uuid:032x}")
}

/// Notes the world of a dolphin that a player uses, as a mind is not told it.
pub(super) fn used(ctx: &mut Ctx, dolphins: &mut Dolphins, event: &PlayerInteractEntity) {
    let HitTarget::Entity(entity) = &event.target else {
        return;
    };
    if entity.kind.trim_start_matches("minecraft:") != "dolphin" {
        return;
    }
    match ctx.world_of(event.player) {
        Ok(world) => dolphins.used(entity.uuid, world),
        Err(e) => ctx.warn(format!("could not find the world of a dolphin: {e}")),
    }
}

/// Dries out, gives Dolphin's Grace and searches for treasure.
pub(super) fn tick(ctx: &mut Ctx, dolphins: &mut Dolphins, batch: &MobBatch) {
    let due = dolphins.tick(batch);
    for uuid in due.dry {
        if let Err(e) = ctx.damage_any(&hyphenless(uuid), "minecraft:dry_out", DRY_DAMAGE) {
            ctx.warn(format!("could not dry a dolphin out: {e}"));
        }
    }
    for uuid in due.graced {
        let uuid = hyphenless(uuid);
        if let Err(e) = ctx.add_effect_any(&uuid, "minecraft:dolphins_grace", 0, GRACE, true) {
            ctx.warn(format!("could not give Dolphin's Grace: {e}"));
        }
    }
    search(ctx, dolphins);
}

fn search(ctx: &mut Ctx, dolphins: &mut Dolphins) {
    let Some((world, at)) = dolphins.next_search() else {
        return;
    };
    let from = block_of(at);
    let mut tickets = Vec::new();
    for structure in TREASURE {
        match ctx.locate_structure(world, structure, from, RADIUS) {
            Ok(ticket) => tickets.push(ticket.0),
            Err(e) => ctx.warn(format!("could not search for treasure: {e}")),
        }
    }
    dolphins.searching(tickets);
}

/// Takes the answer of a search.
pub(super) fn located(dolphins: &mut Dolphins, reply: &Answer<Option<BlockPos>>) {
    let at = reply.result.as_ref().ok().copied().flatten();
    dolphins.found(reply.ticket.0, at.map(|at| [at.x, at.z]));
}
