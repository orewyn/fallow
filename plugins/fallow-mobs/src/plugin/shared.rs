//! What the parts of the plugin that look after one kind of mob share: the players, the
//! names of entities and the worlds that a batch comes from.

use alloc::format;

use orewyn::prelude::*;
use orewyn::world::host::types::handles::WorldHandle as Handle;

/// The name of the entity `uuid` for a call on its data.
pub(super) fn target(uuid: u128) -> String {
    format!("{uuid:032x}")
}

/// Every player with their UUID, from the query `players` of the manifest.
pub(super) fn people(ctx: &Ctx) -> Vec<(PlayerHandle, u128)> {
    let Some(query) = ctx.query("players") else {
        return Vec::new();
    };
    query
        .players()
        .zip(query.column::<[u8; 32]>("host:player/profile").iter())
        .filter_map(|(handle, profile)| {
            Some((handle, u128::from_be_bytes(*profile.first_chunk()?)))
        })
        .collect()
}

/// The worlds that have a player.
///
/// `ponytail:` a mob of a world without one is left alone, as a batch's handle names its
/// world to no call. Upgrade path: a world handle of the contract that the SDK takes.
pub(super) struct People(Vec<WorldHandle>);

impl People {
    pub(super) fn worlds(ctx: &mut Ctx, people: &[(PlayerHandle, u128)]) -> Result<Self, Error> {
        let mut worlds = Vec::new();
        for &(player, _) in people {
            worlds.push(ctx.world_of(player)?);
        }
        Ok(Self(worlds))
    }

    /// The world that the batch of `handle` came from.
    pub(super) fn of(&self, handle: Handle) -> Option<WorldHandle> {
        self.0.iter().copied().find(|w| {
            let w = w.to_wit();
            (w.slot, w.generation) == (handle.slot, handle.generation)
        })
    }
}
