//! Which uses of a villager take the held item instead of opening the trade screen. A use
//! applies before the plugin hears of it, which takes the last item of a stack, so this is
//! noted while the use is decided.

use orewyn::prelude::*;

use super::MOST;

/// The noted uses, by their number.
#[derive(Default)]
pub(super) struct Taken(Vec<u64>);

impl Taken {
    /// Notes a use of a villager by a player who holds what it takes: a name tag with a
    /// name, or a villager's spawn egg.
    pub(super) fn note(&mut self, ctx: &mut Ctx, e: &PlayerInteractEntity) -> Result<(), Error> {
        if !matches!(&e.target, HitTarget::Entity(v) if v.kind == "villager") {
            return Ok(());
        }
        let held = slot::hotbar(ctx.held_slot(e.player)?);
        let takes = ctx.inventory(e.player)?.iter().any(|(slot, item)| {
            *slot == held
                && (item.is("villager_spawn_egg")
                    || (item.is("name_tag") && item.get("minecraft:custom_name").is_some()))
        });
        if takes {
            // A use that another plugin cancels stays until it is the oldest.
            if self.0.len() >= MOST {
                self.0.remove(0);
            }
            self.0.push(e.seq);
        }
        Ok(())
    }

    /// Whether the use of number `seq` was noted.
    pub(super) fn has(&self, seq: u64) -> bool {
        self.0.contains(&seq)
    }
}
