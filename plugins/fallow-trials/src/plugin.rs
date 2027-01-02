//! The plugin `fallow:trials`, which this package and `plugins/fallow` compile.
//! It holds no rule: those are in the library.

use alloc::collections::BTreeMap;

use orewyn::blocks::{BlockUse, ItemCost, Level};
use orewyn::prelude::*;

/// The players of a tick and the spawners near them.
#[path = "plugin/find.rs"]
mod find;
/// What the rules ask of the world.
#[path = "plugin/room.rs"]
mod room;
/// Rolls of loot tables: gear and rewards.
#[path = "plugin/stacks.rs"]
mod stacks;
/// Vaults, which the instance calls for each block.
#[path = "plugin/vaults.rs"]
mod vaults;

/// The gear that waits for its mob to appear.
type Gear = Vec<(EquipmentSlot, Option<Item>)>;

/// What spawners share: the numbers of their mobs and the gear of the newest.
#[derive(Default)]
struct Mobs {
    last_number: u32,
    gear: BTreeMap<u32, Gear>,
}

/// The plugin of the part. One copy looks after every world.
#[orewyn::plugin(id = "fallow:trials")]
#[derive(Default)]
pub(crate) struct Trials {
    spawners: Vec<find::Known>,
    mobs: Mobs,
    vaults: vaults::Vaults,
    /// The last tick it ran in, for the system runs after each call too.
    ran: u64,
}

#[orewyn::handlers(id = "fallow:trials")]
impl Trials {
    #[orewyn::tick]
    fn run(&mut self, ctx: &mut Ctx) {
        if ctx.tick() == self.ran {
            return;
        }
        self.ran = ctx.tick();
        let people = find::people(ctx);
        find::spawners(ctx, &people, &mut self.spawners);
        // A spawner whose block is gone or unloaded is forgotten: its state is saved.
        let mobs = &mut self.mobs;
        self.spawners
            .retain_mut(|known| known.tick(ctx, &people, mobs));
    }

    #[orewyn::block_entity_tick]
    #[expect(clippy::unused_self, reason = "a handler is a method")]
    fn vault(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> Result<(), Error> {
        vaults::tick(ctx, level, at)
    }

    #[orewyn::use_block]
    fn key(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        used: BlockUse,
        _item: &str,
    ) -> Option<ItemCost> {
        self.vaults.click(ctx, level, at, used).unwrap_or_else(|e| {
            ctx.warn(alloc::format!("could not use a vault: {e}"));
            None
        })
    }

    #[orewyn::on_world("orewyn:world/entity-spawned")]
    fn spawned(&mut self, ctx: &mut Ctx, event: &WorldEvent) {
        let Some(entity) = &event.entity else {
            return;
        };
        if entity.plugin != "fallow:trials" {
            return;
        }
        if let Some(gear) = self.mobs.gear.remove(&entity.number)
            && let Err(e) = ctx.equip_any(entity.uuid, &gear)
        {
            ctx.warn(alloc::format!("a trial mob keeps no gear: {e}"));
        }
    }
}
