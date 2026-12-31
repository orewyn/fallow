//! Shears in the hand take a saddle, a harness, a carpet or armour off a mob.
//!
//! A decision changes nothing, so [`Gear::used`] only says whether the click is one, and the
//! gear comes off in [`Gear::tick`]. A click on a mob that wears nothing to shear goes on.
//!
//! `ponytail:` no plugin reads leashes, so shears take the gear of a leashed mob before they
//! cut its lead. Upgrade path: the leash in the rows of `mobs_near`.

use alloc::format;

use fallow_nearby::hear;
use orewyn::Uuid;
use orewyn::nbt_data::{DataTarget, Tag};
use orewyn::prelude::*;

use crate::tool::{self, Tool};

const SHEARS: &str = "minecraft:shears";
/// The most clicks that wait, for the tick or for the data of a wolf.
const MOST: usize = 64;

/// The slot from which shears take `item`, and the sound that it then makes, as the
/// `equippable` components of vanilla 26.4.1 say.
fn comes_off(item: &str) -> Option<(EquipmentSlot, &'static str)> {
    let name = item.strip_prefix("minecraft:")?;
    let body = |sound| Some((EquipmentSlot::Body, sound));
    match name {
        "saddle" => Some((EquipmentSlot::Saddle, "item.saddle.unequip")),
        "wolf_armor" => body("item.armor.unequip_wolf"),
        "moss_carpet" | "pale_moss_carpet" => None,
        _ if name.ends_with("_harness") => body("entity.happy_ghast.unequip"),
        _ if name.ends_with("_carpet") => body("item.llama_carpet.unequip"),
        _ if name.ends_with("_horse_armor") => body("item.horse_armor.unequip"),
        _ if name.ends_with("_nautilus_armor") => body("item.armor.unequip_nautilus"),
        _ => None,
    }
}

/// Whether the curse of binding holds `item` on.
fn binds(item: &Item) -> bool {
    matches!(
        item.get("minecraft:enchantments"),
        Some(Tag::Compound(all)) if all.contains_key("minecraft:binding_curse")
    )
}

/// One thing that shears are about to take off a mob.
#[derive(Debug)]
struct Shorn {
    hand: Tool,
    world: WorldHandle,
    mob: Uuid,
    feet: Vec3,
    slot: EquipmentSlot,
    item: Item,
    sound: &'static str,
    wolf: bool,
}

/// What the mob of the click wears that the player's shears take off.
fn shearable(ctx: &mut Ctx, used: &PlayerInteractEntity) -> Result<Option<Shorn>, Error> {
    let HitTarget::Entity(mob) = &used.target else {
        return Ok(None);
    };
    let trades = matches!(mob.kind.as_str(), "villager" | "wandering_trader");
    if trades || !mob.plugin.is_empty() {
        return Ok(None);
    }
    let hand = Tool::of(ctx, used.player, used.hand)?;
    if !hand.held(ctx)?.is_some_and(|held| held.is(SHEARS))
        || ctx.game_mode(used.player)? == GameMode::Spectator
        || ctx.stance(used.player)?.sneaking
    {
        return Ok(None);
    }
    let world = ctx.world_of(used.player)?;
    let near = ctx.mobs_near(world, mob.position, 0.5)?;
    let Some(found) = near.iter().find(|near| near.uuid == mob.uuid) else {
        return Ok(None);
    };
    let worn = [EquipmentSlot::Body, EquipmentSlot::Saddle]
        .into_iter()
        .find_map(|slot| {
            let item = found.worn(slot)?;
            let (from, sound) = comes_off(item.id())?;
            (from == slot && (hand.creative || !binds(item))).then(|| (slot, item.clone(), sound))
        });
    Ok(worn.map(|(slot, item, sound)| Shorn {
        hand,
        world,
        mob: mob.uuid,
        feet: mob.position,
        slot,
        item,
        sound,
        wolf: mob.kind == "wolf",
    }))
}

/// Empties the slot, drops what was in it, wears the shears and tells the advancements. A
/// ridden mob keeps its gear, which no decide handler can tell.
fn take_off(ctx: &mut Ctx, shorn: &Shorn) -> Result<(), Error> {
    let seat = ctx.riding_any(shorn.mob)?;
    if seat.is_some_and(|seat| !seat.riders.is_empty()) {
        return Ok(());
    }
    ctx.equip_any(shorn.mob, &[(shorn.slot, None)])?;
    // `ponytail:` a plugin does not read the height of a mob. Upgrade path: its box.
    let at = Vec3::new(shorn.feet.x, shorn.feet.y + 1.0, shorn.feet.z);
    ctx.spawn_item(shorn.world, at, Vec3::new(0.0, 0.2, 0.0), &shorn.item, 10)?;
    let sound = Sound::new(shorn.sound).category(SoundCategory::Neutral);
    hear(ctx, shorn.world, shorn.feet, &sound)?;
    shorn.hand.wear(ctx, tool::SHEARS, 1)?;
    ctx.raise_player_sheared_equipment(shorn.hand.player, shorn.mob, &shorn.item)
}

/// Whether the data of a wolf names the player as its `Owner`.
fn owns(ctx: &mut Ctx, player: PlayerHandle, data: Option<&Tag>) -> Result<bool, Error> {
    let Some(Tag::Compound(data)) = data else {
        return Ok(false);
    };
    let Some(Tag::IntArray(owner)) = data.get("Owner") else {
        return Ok(false);
    };
    let [a, b, c, d] = owner[..] else {
        return Ok(false);
    };
    let id = [a, b, c, d].iter().fold(0_u128, |id, part| {
        (id << 32) | u128::from(part.cast_unsigned())
    });
    Ok(ctx
        .player_by_uuid(Uuid(id))?
        .is_some_and(|found| found.handle == player))
}

/// The gear that shears are taking off mobs.
#[derive(Debug, Default)]
pub struct Gear {
    /// What the next tick takes off, or asks the owner of.
    due: Vec<Shorn>,
    /// The wolves whose owner is being read: only the owner takes its armour off.
    wolves: Vec<(Ticket, Shorn)>,
}

impl Gear {
    /// Takes the click if it is one of shears on gear, which the caller then cancels.
    ///
    /// # Errors
    ///
    /// When the instance refuses a read, or a handle is stale.
    pub fn used(&mut self, ctx: &mut Ctx, used: &PlayerInteractEntity) -> Result<bool, Error> {
        let Some(shorn) = shearable(ctx, used)? else {
            return Ok(false);
        };
        let waits = self.due.iter().chain(self.wolves.iter().map(|w| &w.1));
        if waits.into_iter().any(|other| other.mob == shorn.mob) {
            return Ok(true);
        }
        if self.due.len() >= MOST {
            return Ok(false);
        }
        self.due.push(shorn);
        Ok(true)
    }

    /// Takes off what was clicked since the last tick, and asks who owns a wolf.
    ///
    /// # Errors
    ///
    /// When the instance refuses a change, or a handle is stale.
    pub fn tick(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        for shorn in core::mem::take(&mut self.due) {
            if shorn.wolf {
                if self.wolves.len() >= MOST {
                    self.wolves.remove(0);
                }
                let ticket = ctx.fetch_data(DataTarget::Entity(shorn.mob), "")?;
                self.wolves.push((ticket, shorn));
            } else {
                take_off(ctx, &shorn)?;
            }
        }
        Ok(())
    }

    /// Takes in the data of a wolf that was asked for.
    pub fn read(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<Tag>>) {
        let Some(at) = self.wolves.iter().position(|w| w.0 == reply.ticket) else {
            return;
        };
        let (_, shorn) = self.wolves.remove(at);
        let data = reply.result.as_ref().ok().and_then(|d| d.first());
        let done = owns(ctx, shorn.hand.player, data)
            .and_then(|owner| if owner { take_off(ctx, &shorn) } else { Ok(()) });
        if let Err(e) = done {
            ctx.warn(format!("could not take the armour off a wolf: {e}"));
        }
    }
}
