//! The plugin `fallow:mobs/villager`: the trade of the villagers of the instance's worlds, in
//! place of `vanilla:trading`, which the instance turns off. It holds no rule: those are in
//! the library.

use alloc::format;

use fallow_mobs::{Merchant, draw};
use fallow_nearby::{feet, hear};
use orewyn::data::EntityName;
use orewyn::nbt_data::{DataTarget, Tag};
use orewyn::prelude::*;
use orewyn::{Answer, Ticket, vanilla_data};

const ID: &str = "fallow:mobs/villager";
/// The number of the trade screen: a player sees one at a time.
const MENU: u32 = 1;
/// Keeps the draws of trading apart from other draws.
const SALT: u64 = 0x7472_6164;
/// The most players whose use or screen is kept. The oldest goes first.
const MOST: usize = 1024;

/// A villager that a player uses.
struct Used {
    player: PlayerHandle,
    world: String,
    uuid: u128,
    at: Vec3,
}

/// The plugin of the villager trade.
#[orewyn::plugin(id = "fallow:mobs/villager")]
#[derive(Default)]
pub(crate) struct Villager {
    /// The uses whose villager data is on its way.
    asked: Vec<(Ticket, Used)>,
    /// The trade screens that are open.
    open: Vec<(Used, Merchant)>,
}

fn target(uuid: u128) -> String {
    format!("{uuid:032x}")
}

/// How far from a villager a player can stand and still use it. A use out of reach is
/// raised too.
const REACH: f64 = 6.0;

/// Whether the player holds what a villager takes before it trades: a name tag with a
/// name, or a villager's spawn egg.
///
/// `ponytail:` the last one of a stack is used up before the plugins hear of the use, so it
/// opens the screen too. Upgrade path: note it when the use is decided, which holds every
/// use of an entity back a tick.
fn holds_other_use(ctx: &mut Ctx, player: PlayerHandle) -> Result<bool, Error> {
    let held = orewyn::items::slot::hotbar(ctx.held_slot(player)?);
    Ok(ctx.inventory(player)?.iter().any(|(slot, item)| {
        *slot == held
            && (item.is("villager_spawn_egg")
                || (item.is("name_tag") && item.get("minecraft:custom_name").is_some()))
    }))
}

fn count(ctx: &mut Ctx, player: PlayerHandle, statistic: &str, amount: u16) {
    // Counting is off with the part of statistics, which is no fault of the trade.
    let _ = ctx.add_statistic(player, StatKind::Custom, statistic, amount.into());
}

fn villager_sound(ctx: &mut Ctx, used: &Used, name: &str) -> Result<(), Error> {
    let world = ctx.world(&used.world)?;
    let sound = Sound::new(name).category(SoundCategory::Neutral);
    hear(ctx, world, used.at, &sound)
}

fn keep(ctx: &mut Ctx, uuid: u128, merchant: &Merchant) -> Result<(), Error> {
    ctx.merge_data_tag(DataTarget::Entity(&target(uuid)), "", merchant.saved())
}

/// Adds the offers of `level` to the villager's.
fn learn(ctx: &mut Ctx, used: &Used, merchant: &mut Merchant, level: u32) -> Result<(), Error> {
    // The low half of the UUID tells the villagers apart.
    #[expect(clippy::cast_possible_truncation, reason = "a seed")]
    let mut random = ctx.random(used.uuid as u64 ^ SALT ^ u64::from(level));
    let drawn = draw(merchant, level, vanilla_data::read, &mut random)?;
    merchant.offers.get_or_insert_default().extend(drawn);
    Ok(())
}

fn show(ctx: &mut Ctx, used: &Used, merchant: &Merchant) -> Result<bool, Error> {
    let Some(menu) = merchant.menu() else {
        return Ok(false);
    };
    ctx.open_trades(used.player, MENU, EntityName::Uuid(used.uuid), &menu)?;
    Ok(true)
}

/// Grants vanilla's two advancements of trading.
fn advance(ctx: &mut Ctx, player: PlayerHandle) {
    // `ponytail:` an advancement of a data pack with a `villager_trade` trigger is not
    // given. Upgrade path: orewyn#2408.
    let high = feet(ctx, player).is_some_and(|p| p.y >= 319.0);
    // Advancements are off with their part, which is no fault of the trade.
    let _ = ctx.grant_criterion(player, "minecraft:adventure/trade", "traded");
    if high {
        let id = "minecraft:adventure/trade_at_world_height";
        let _ = ctx.grant_criterion(player, id, "trade_at_world_height");
    }
}

impl Villager {
    /// What the villager does for who used it, once its data is read.
    fn answer(&mut self, ctx: &mut Ctx, used: Used, data: &Tag) -> Result<(), Error> {
        let merchant = Merchant::read(data);
        if merchant.as_ref().is_some_and(|m| m.baby) {
            return villager_sound(ctx, &used, "entity.villager.no");
        }
        count(ctx, used.player, "minecraft:talked_to_villager", 1);
        let Some(mut merchant) = merchant.filter(Merchant::trades) else {
            return villager_sound(ctx, &used, "entity.villager.no");
        };
        if merchant.offers.is_none() {
            let level = merchant.level;
            learn(ctx, &used, &mut merchant, level)?;
            keep(ctx, used.uuid, &merchant)?;
        }
        if !show(ctx, &used, &merchant)? {
            return villager_sound(ctx, &used, "entity.villager.no");
        }
        self.open.retain(|(other, _)| other.player != used.player);
        if self.open.len() >= MOST {
            self.open.remove(0);
        }
        self.open.push((used, merchant));
        Ok(())
    }

    /// Gives the villager and the player what the trades of one click bring.
    fn trade(&mut self, ctx: &mut Ctx, event: &PlayerMenuTrade) -> Result<(), Error> {
        let Some((used, merchant)) = self.open.iter_mut().find(|(u, _)| u.player == event.player)
        else {
            return Ok(());
        };
        let mut random = ctx.random(SALT ^ event.seq);
        let Some(taken) = merchant.take(event.offer.into(), event.times, &mut random) else {
            return Ok(());
        };
        for level in taken.first_new_level..=merchant.level {
            learn(ctx, used, merchant, level)?;
        }
        keep(ctx, used.uuid, merchant)?;
        // Shows the new experience, level and offers.
        show(ctx, used, merchant)?;
        if taken.experience > 0 {
            let world = ctx.world(&used.world)?;
            let at = used.at + Vec3::new(0.0, 0.5, 0.0);
            ctx.spawn_experience(world, at, taken.experience)?;
        }
        count(
            ctx,
            event.player,
            "minecraft:traded_with_villager",
            event.times,
        );
        advance(ctx, event.player);
        villager_sound(ctx, used, "entity.villager.yes")
    }
}

#[orewyn::handlers(id = "fallow:mobs/villager")]
impl Villager {
    #[orewyn::react("orewyn:player/interact-entity")]
    fn used(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerInteractEntity>) -> Result<(), Error> {
        let HitTarget::Entity(villager) = &r.event.target else {
            return Ok(());
        };
        let player = r.event.player;
        // A plugin's villager trades as its plugin says.
        if !villager.plugin.is_empty()
            || villager.kind != "villager"
            || r.event.hand != Hand::Main
            || ctx.game_mode(player)? == GameMode::Spectator
            || feet(ctx, player).is_some_and(|p| {
                let off = p - villager.position;
                off.x * off.x + off.y * off.y + off.z * off.z > REACH * REACH
            })
            || holds_other_use(ctx, player)?
        {
            return Ok(());
        }
        let ticket = ctx.fetch_data(DataTarget::Entity(&target(villager.uuid)), "")?;
        if self.asked.len() >= MOST {
            self.asked.remove(0);
        }
        let used = Used {
            player,
            world: r.world.into(),
            uuid: villager.uuid,
            at: villager.position,
        };
        self.asked.push((ticket, used));
        Ok(())
    }

    #[orewyn::data_read]
    fn read(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<Tag>>) -> Result<(), Error> {
        let Some(at) = self.asked.iter().position(|(t, _)| *t == reply.ticket) else {
            return Ok(());
        };
        let (_, used) = self.asked.remove(at);
        // A villager that is gone by now has no data.
        match reply.result.as_ref().ok().and_then(|d| d.first()) {
            Some(data) => self.answer(ctx, used, data),
            None => Ok(()),
        }
    }

    #[orewyn::react("orewyn:player/menu-trade")]
    fn traded(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerMenuTrade>) -> Result<(), Error> {
        if r.event.plugin != ID || r.event.menu != MENU {
            return Ok(());
        }
        self.trade(ctx, &r.event)
    }

    #[orewyn::react("orewyn:player/menu-closed")]
    fn closed(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerMenuClosed>) {
        if r.event.plugin == ID {
            // A trade of the same tick showed the screen again: close it.
            if let Err(why) = ctx.close_menu(r.event.player, MENU) {
                ctx.warn(why.message());
            }
            self.open.retain(|(used, _)| used.player != r.event.player);
        }
    }
}
