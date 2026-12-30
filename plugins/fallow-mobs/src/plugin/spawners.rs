//! The plugin that runs monster spawners in place of Orewyn's.

use fallow_mobs::spawners::Spawners;
use orewyn::blocks::Level;
use orewyn::prelude::*;

/// It claims the tick of `minecraft:spawner`, so Orewyn's spawners rest while it runs.
#[orewyn::plugin(id = "fallow:mobs/spawners")]
#[derive(Default)]
pub(crate) struct MonsterSpawners {
    spawners: Spawners,
}

#[orewyn::handlers(id = "fallow:mobs/spawners")]
impl MonsterSpawners {
    #[orewyn::block_entity_tick]
    fn tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> Result<(), Error> {
        self.spawners.tick(ctx, level, at)
    }
}
