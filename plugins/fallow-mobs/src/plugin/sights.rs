//! What a mind cannot work out from its own mob: who was called and who is seen.

use fallow_mobs::{Kind, Sights, call_packs};
use orewyn::chunks::db::{decode, encode};
use orewyn::chunks::mobs::MobBatch;
use orewyn::world::host::rays::query;
use orewyn::world::host::types::handles::WorldHandle as Handle;

/// Calls the packs of the batch of `world`, and tells each mob that looks around now whom it
/// sees.
pub(super) fn before_minds(sights: &mut Sights, world: Handle, batch: &mut MobBatch) {
    call_packs(batch);
    sights.tell(world.slot, batch, Kind::of, |rays| {
        // It takes the permission `host:rays/read`, and fails in a world without physics.
        decode(&query::trace(world, &encode(&rays.to_vec())).ok()?)
    });
}
