//! `/give`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

/// Gives `count` of the item `id` to `player`, in stacks as large as the item allows. What
/// does not fit drops at the player's feet.
///
/// # Errors
///
/// When there is no such item, or the player is gone.
pub fn give(ctx: &mut Ctx, player: PlayerHandle, id: &str, count: u32) -> Result<Text, Error> {
    let properties = ctx
        .item_properties(id)
        .map_err(|_| Error::from(format!("Unknown item '{id}'")))?;
    let name = ctx.player_name(player)?;
    let stack = u32::from(properties.max_stack.max(1));
    let mut left = count;
    let mut stacks = Vec::new();
    while left > 0 {
        let take = left.min(stack);
        stacks.push(Item::new(id).count(u8::try_from(take).unwrap_or(u8::MAX)));
        left -= take;
    }
    ctx.give_items(player, &stacks)?;
    Ok(text!("Gave {count} {id} to {name}"))
}
