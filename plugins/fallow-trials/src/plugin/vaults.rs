//! The vaults of the world: their ticks and the clicks on them.

use alloc::collections::BTreeMap;

use fallow_trials::vault::{Config, Machine, State, Vault};
use orewyn::blocks::{BlockUse, ItemCost, Level};
use orewyn::nbt::{self, Compound};
use orewyn::prelude::*;

/// What the rules ask of the world.
#[path = "vaults/room.rs"]
mod room;

use room::At;

/// The vaults that have refused a key, and when.
#[derive(Default)]
pub(super) struct Vaults {
    refused: BTreeMap<(WorldHandle, BlockPos), u64>,
}

/// A vault of a loaded chunk.
struct Found {
    entity: Compound,
    config: Config,
    vault: Vault,
    state: State,
    facing: String,
    ominous: bool,
}

// ponytail: the block entity is read and parsed again each tick; keep it by its
// bytes, as the monster spawners do, if vaults cost.
fn find(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> Result<Option<Found>, Error> {
    let Some(state) = level.get(at) else {
        return Ok(None);
    };
    let name = ctx.block_state_name(state)?;
    let Some(properties) = name
        .strip_prefix("minecraft:vault[")
        .and_then(|p| p.strip_suffix(']'))
    else {
        return Ok(None);
    };
    let get = |key: &str| {
        properties
            .split(',')
            .find_map(|p| p.strip_prefix(key)?.strip_prefix('='))
    };
    let Some(state) = get("vault_state").and_then(State::named) else {
        return Ok(None);
    };
    let (facing, ominous) = (get("facing").unwrap_or("north"), get("ominous"));
    let Some(bytes) = level.block_entity(at)? else {
        return Ok(None);
    };
    let entity = nbt::read_unnamed(&bytes).map_err(|_| Error::new("a vault does not read"))?;
    Ok(Some(Found {
        config: Config::of_entity(&entity),
        vault: Vault::read(&entity),
        entity,
        state,
        facing: facing.into(),
        ominous: ominous == Some("true"),
    }))
}

impl Found {
    /// Writes back what changed since the vault was found.
    fn save(
        mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        before: (State, &Vault),
    ) -> Result<(), Error> {
        if self.state != before.0 {
            let state = ctx.block_state(&alloc::format!(
                "minecraft:vault[facing={},ominous={},vault_state={}]",
                self.facing,
                self.ominous,
                self.state.name()
            ))?;
            level.set(at, state)?;
        }
        if self.vault != *before.1 {
            self.vault.write(&mut self.entity, &self.config);
            level.set_block_entity(at, &nbt::write_unnamed(&self.entity))?;
        }
        Ok(())
    }
}

/// The stack that `player` holds in `hand`.
fn held(ctx: &Ctx, player: PlayerHandle, hand: Hand) -> Result<Option<Item>, Error> {
    let at = match hand {
        Hand::Off => slot::OFF_HAND,
        Hand::Main => slot::hotbar(ctx.held_slot(player)?),
    };
    let found = ctx.inventory(player)?.into_iter().find(|s| s.0 == at);
    Ok(found.map(|s| s.1))
}

/// One game tick of the vault at `at`.
pub(super) fn tick(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> Result<(), Error> {
    let Some(mut found) = find(ctx, level, at)? else {
        return Ok(());
    };
    let (state, vault) = (found.state, found.vault.clone());
    let mut room = At::new(ctx, level, at)?;
    let mut machine = Machine {
        vault: &mut found.vault,
        config: &found.config,
        state,
        room: &mut room,
    };
    machine.tick();
    found.state = machine.state;
    found.save(ctx, level, at, (state, &vault))
}

impl Vaults {
    /// A click on a vault with an item: the cost when the vault took the click.
    pub(super) fn click(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        used: BlockUse,
    ) -> Result<Option<ItemCost>, Error> {
        let Some(item) = held(ctx, used.player, used.hand)? else {
            return Ok(None);
        };
        let Some(mut found) = find(ctx, level, at)? else {
            return Ok(None);
        };
        let players = ctx.players()?;
        let Some(uuid) = players.iter().find(|p| p.handle == used.player) else {
            return Ok(None);
        };
        let uuid = uuid.uuid.0;
        let world = level.world();
        let (state, vault) = (found.state, found.vault.clone());
        let mut refused = self.refused.get(&(world, at)).copied();
        let mut room = At::new(ctx, level, at)?;
        let mut machine = Machine {
            vault: &mut found.vault,
            config: &found.config,
            state,
            room: &mut room,
        };
        let accepted = machine.accepts(uuid, &item, &mut refused);
        if let Some(at_tick) = refused {
            self.refused.insert((world, at), at_tick);
        }
        let Some(true) = accepted else {
            return Ok(accepted.map(|_| ItemCost::Keep));
        };
        let prize = room.roll(&found.config.loot_table, used.player, &item);
        if prize.is_empty() {
            return Ok(Some(ItemCost::Keep));
        }
        let mut machine = Machine {
            vault: &mut found.vault,
            config: &found.config,
            state,
            room: &mut room,
        };
        machine.unlock(uuid, prize);
        found.state = machine.state;
        let count = found.config.key.as_ref().map_or(1, Item::amount);
        found.save(ctx, level, at, (state, &vault))?;
        pay(ctx, used.player, &item, count)?;
        Ok(Some(ItemCost::UseOne))
    }
}

/// Counts the use of the key and takes what a key of more than one item costs
/// beyond the one that [`ItemCost::UseOne`] takes.
fn pay(ctx: &mut Ctx, player: PlayerHandle, key: &Item, count: u8) -> Result<(), Error> {
    ctx.add_statistic(player, StatKind::Used, key.id(), 1)?;
    if count > 1 && ctx.game_mode(player)? != GameMode::Creative {
        ctx.take_items(player, key.id(), u32::from(count) - 1)?;
    }
    Ok(())
}
