//! The plugin `fallow:maps`, which this package and `plugins/fallow` compile.
//! It gives a player a new map for the empty map that they use, zooms a map out with paper
//! and marks banners on it. Orewyn keeps and shows maps, and does none of this by itself.
//! The land is not drawn yet (#317).

use fallow_nearby::positions;
use orewyn::blocks::Level;
use orewyn::maps::MapBanner;
use orewyn::nbt;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;
use orewyn::recipe::Crafted;

const EMPTY: &str = "minecraft:map";
const FILLED: &str = "minecraft:filled_map";
const PAPER: &str = "minecraft:paper";
const MAP_ID: &str = "minecraft:map_id";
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

    #[orewyn::react("orewyn:player/use-item-on-block")]
    fn used_on(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerUseItemOnBlock>) {
        let event = &r.event;
        let color = banner_color(&event.block_id);
        if event.item != FILLED || color.is_none() {
            return;
        }
        // Fails for a banner outside the map, and for a player who is gone.
        let _ = color.map(|color| toggle(ctx, event.player, event.block, color));
    }

    #[orewyn::craft]
    fn craft(
        &mut self,
        _ctx: &mut Ctx,
        _level: &mut Level<'_>,
        grid: &[Option<Item>],
    ) -> Option<Crafted> {
        zoomed(grid)
    }
}

/// A filled map in the middle of eight paper, as vanilla's `MapExtendingRecipe`. Orewyn makes
/// the wider map when the result is taken, and shows none for a map that cannot get wider.
fn zoomed(grid: &[Option<Item>]) -> Option<Crafted> {
    let [a, b, c, d, Some(map), e, f, g, h] = grid else {
        return None;
    };
    let paper = [a, b, c, d, e, f, g, h]
        .iter()
        .all(|item| item.as_ref().is_some_and(|i| i.id() == PAPER));
    (map.id() == FILLED && paper).then(|| Crafted {
        becomes: map
            .clone()
            .component("minecraft:map_post_processing", Tag::Int(1)),
        remainders: Vec::new(),
    })
}

/// The dye colour of a banner, `None` for another block.
fn banner_color(block: &str) -> Option<&str> {
    let name = block.strip_prefix("minecraft:")?;
    let name = name.split('[').next()?.strip_suffix("_banner")?;
    Some(name.strip_suffix("_wall").unwrap_or(name))
}

/// Marks the banner on the held map, or takes its mark off, as vanilla's `toggleBanner`.
fn toggle(ctx: &mut Ctx, player: PlayerHandle, at: BlockPos, color: &str) -> Result<(), Error> {
    if matches!(
        ctx.game_mode(player)?,
        GameMode::Spectator | GameMode::Adventure
    ) {
        return Ok(());
    }
    let slot = slot::hotbar(ctx.held_slot(player)?);
    let carried = ctx.inventory(player)?;
    let held = carried.into_iter().find(|s| s.0 == slot);
    let Some(Tag::Int(map)) = held.as_ref().and_then(|s| s.1.get(MAP_ID)) else {
        return Ok(());
    };
    let map = *map;
    let banner = MapBanner {
        at,
        color: color.into(),
        name: custom_name(ctx, player, at)?,
    };
    if ctx.map_banners(map)?.contains(&banner) {
        ctx.remove_map_banner(map, at)
    } else {
        ctx.add_map_banner(map, &banner)
    }
}

/// The name of the banner at `at`.
fn custom_name(ctx: &mut Ctx, player: PlayerHandle, at: BlockPos) -> Result<Option<Tag>, Error> {
    let world = ctx.world_of(player)?;
    let entities = ctx.block_entities(world, &[[at.x >> 4, at.z >> 4]])?;
    let entity = entities.into_iter().find(|e| e.at == at);
    let data = entity.and_then(|e| nbt::read_unnamed(&e.nbt).ok());
    Ok(data.and_then(|mut data| data.remove("CustomName")))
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
