//! Who got up in the morning. No event tells it: a plugin skips the night and wakes the
//! sleepers itself, so this looks at who lies in a bed.

use alloc::collections::BTreeMap;

use orewyn::prelude::{BlockPos, Ctx, Error, PlayerHandle, WorldHandle};

use super::{MOST_WOKEN, Vec};

const DAY: u64 = 24_000;
/// From this time of day on, players may lie down.
const EVENING: u64 = 12_000;
/// Until this time of day, who got up did so because the night was over.
const EARLY: u64 = 200;

/// How long after a player got up the morning may still come. The time and the wake of a
/// skipped night do not show at once.
const LATE: u64 = 20;

/// The players who lie in a bed, with its head and the tick in which they were last seen in it.
#[derive(Default)]
pub(crate) struct Mornings {
    abed: BTreeMap<PlayerHandle, (BlockPos, u64)>,
}

impl Mornings {
    /// Adds to `woken` the beds that players got up from this morning.
    pub(crate) fn watch(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        woken: &mut Vec<BlockPos>,
    ) -> Result<(), Error> {
        let time = ctx.world_time(world)? % DAY;
        let now = ctx.tick();
        if time >= EVENING {
            for player in ctx.online_players()? {
                if let Some(bed) = ctx.bed(player)? {
                    self.abed.insert(player, (bed, now));
                }
            }
        }
        self.abed.retain(|&player, &mut (bed, seen)| {
            // A player who left has no bed either, and no mob is beside them.
            if ctx.bed(player).ok().flatten().is_some() {
                return true;
            }
            if time >= EARLY {
                return now.saturating_sub(seen) < LATE;
            }
            if woken.len() < MOST_WOKEN {
                woken.push(bed);
            }
            false
        });
        Ok(())
    }
}
