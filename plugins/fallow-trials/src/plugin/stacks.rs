//! Rolls of loot tables: the gear of a mob and the rewards.

use orewyn::prelude::*;

/// The stacks of one roll of `table`, as items.
pub(super) fn roll(ctx: &mut Ctx, table: &str, seed: u64) -> Vec<Item> {
    let seed = i64::from_le_bytes(seed.to_le_bytes());
    match ctx.roll_loot(table, seed) {
        Ok(stacks) => stacks.iter().map(fallow_trials::item).collect(),
        Err(e) => {
            ctx.warn(alloc::format!("the loot table {table} gave nothing: {e}"));
            Vec::new()
        }
    }
}
