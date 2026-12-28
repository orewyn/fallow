//! The plugin `fallow:maps`, which this package and `plugins/fallow` compile.
//! It gives a player a new map for the empty map that they use. orewyn keeps and shows
//! maps, and makes none by itself. The land is not drawn yet (#317).

use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

const EMPTY: &str = "minecraft:map";
const FILLED: &str = "minecraft:filled_map";
/// The blocks up to which others hear the map being made.
const EARSHOT: f64 = 16.0;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:maps")]
#[derive(Default)]
pub(crate) struct Maps {
    /// Who used a map in the tick `tick`: the inventory shows a use only from the next one,
    /// so a second use of the same tick would get a map for nothing.
    used: Vec<PlayerHandle>,
    tick: u64,
}

#[orewyn::handlers(id = "fallow:maps")]
impl Maps {
    #[orewyn::react("orewyn:player/use-item")]
    fn used(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerUseItem>) {
        let event = &r.event;
        if event.item.as_deref() != Some(EMPTY) {
            return;
        }
        if self.tick != ctx.tick() {
            self.tick = ctx.tick();
            self.used.clear();
        }
        if self.used.contains(&event.player) {
            return;
        }
        self.used.push(event.player);
        // Fails only for a player who is gone, or in an instance that keeps no maps.
        let _ = fill(ctx, event.player, event.hand);
    }
}

/// Where each player is.
fn positions(ctx: &Ctx) -> Vec<(PlayerHandle, [f64; 3])> {
    let Some(query) = ctx.query("players") else {
        return Vec::new();
    };
    query
        .players()
        .zip(query.column::<[u8; 40]>("host:player/position").iter())
        .filter_map(|(player, row)| {
            let number = |at: usize| row.get(at..)?.first_chunk().copied();
            let [x, y, z] = [8, 16, 24].map(|at| number(at).map(f64::from_le_bytes));
            Some((player, [x?, y?, z?]))
        })
        .collect()
}

/// The block that holds a coordinate.
fn block(at: f64) -> i32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a block coordinate; saturates"
    )]
    let whole = at as i32;
    whole - i32::from(f64::from(whole) > at)
}

/// Uses one empty map of a hand, as vanilla's `EmptyMapItem`.
fn fill(ctx: &mut Ctx, player: PlayerHandle, hand: Hand) -> Result<(), Error> {
    let mode = ctx.game_mode(player)?;
    if mode == GameMode::Spectator {
        return Ok(());
    }
    let slot = match hand {
        Hand::Main => slot::hotbar(ctx.held_slot(player)?),
        Hand::Off => slot::OFF_HAND,
    };
    let carried = ctx.inventory(player)?;
    let Some((_, empty)) = carried
        .into_iter()
        .find(|s| s.0 == slot && s.1.id() == EMPTY)
    else {
        return Ok(());
    };
    let players = positions(ctx);
    let Some(&(_, at)) = players.iter().find(|p| p.0 == player) else {
        return Ok(());
    };
    let world = ctx.world_of(player)?;
    let id = ctx.create_map(world, block(at[0]), block(at[2]), 0)?;
    let filled = Item::new(FILLED).component("minecraft:map_id", Tag::Int(id));
    let left = empty.amount().saturating_sub(1);
    if mode == GameMode::Creative {
        ctx.give_items(player, &[filled])?;
    } else if left == 0 {
        ctx.set_slot(player, slot, Some(&filled))?;
    } else {
        ctx.set_slot(player, slot, Some(&empty.count(left)))?;
        ctx.give_items(player, &[filled])?;
    }
    ctx.add_statistic(player, StatKind::Used, EMPTY, 1)?;
    made_sound(ctx, &players, world, at)
}

/// The sound of a map being made, to everyone near.
fn made_sound(
    ctx: &mut Ctx,
    players: &[(PlayerHandle, [f64; 3])],
    world: WorldHandle,
    at: [f64; 3],
) -> Result<(), Error> {
    let sound = Sound::new("ui.cartography_table.take_result").category(SoundCategory::Player);
    for &(listener, position) in players {
        let apart: f64 = position
            .iter()
            .zip(at)
            .map(|(a, b)| (a - b) * (a - b))
            .sum();
        if apart < EARSHOT * EARSHOT && ctx.world_of(listener)? == world {
            ctx.play_sound(listener, &sound, at)?;
        }
    }
    Ok(())
}
