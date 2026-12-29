//! What has slots: a container block, a player or a mob.

use alloc::format;

use orewyn::Uuid;
use orewyn::cmd::Entity;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

use super::{ItemPlace, nbt, slots};
use crate::loaded::check_loaded;

/// The entity types of vanilla that wear and hold nothing.
const BARE: [&str; 37] = [
    "area_effect_cloud",
    "arrow",
    "block_display",
    "breeze_wind_charge",
    "dragon_fireball",
    "egg",
    "end_crystal",
    "ender_pearl",
    "evoker_fangs",
    "experience_bottle",
    "experience_orb",
    "eye_of_ender",
    "falling_block",
    "fireball",
    "firework_rocket",
    "fishing_bobber",
    "glow_item_frame",
    "interaction",
    "item",
    "item_display",
    "item_frame",
    "leash_knot",
    "lightning_bolt",
    "lingering_potion",
    "llama_spit",
    "marker",
    "ominous_item_spawner",
    "painting",
    "shulker_bullet",
    "small_fireball",
    "snowball",
    "spectral_arrow",
    "splash_potion",
    "text_display",
    "tnt",
    "trident",
    "wind_charge",
];

/// The other types without equipment: every boat and minecart, and the skull of a wither.
fn bare(kind: &str) -> bool {
    let kind = kind.strip_prefix("minecraft:").unwrap_or(kind);
    BARE.contains(&kind)
        || kind == "wither_skull"
        || ["boat", "raft", "minecart"]
            .iter()
            .any(|end| kind.ends_with(end))
}

/// The equipment slot of a mob that has the number `number`.
fn worn_at(number: u16) -> Option<EquipmentSlot> {
    Some(match number {
        slots::MAIN_HAND => EquipmentSlot::MainHand,
        slots::OFF_HAND => EquipmentSlot::OffHand,
        100 => EquipmentSlot::Feet,
        101 => EquipmentSlot::Legs,
        102 => EquipmentSlot::Chest,
        slots::HEAD => EquipmentSlot::Head,
        _ => return None,
    })
}

/// The slot of a player's window that has the number `number`, while `held` is in hand.
fn window(number: u16, held: u8) -> Option<u8> {
    Some(match number {
        0..=8 => slot::hotbar(u8::try_from(number).ok()?),
        9..=35 => u8::try_from(number).ok()?,
        slots::MAIN_HAND => slot::hotbar(held),
        slots::OFF_HAND => slot::OFF_HAND,
        100 => slot::FEET,
        101 => slot::LEGS,
        102 => slot::CHEST,
        slots::HEAD => slot::HEAD,
        _ => return None,
    })
}

/// Whether the entity is a mob with one of the slots, whose equipment can be read.
pub(crate) fn wears(entity: &Entity, wanted: &[u16]) -> bool {
    entity.player.is_none() && !bare(&entity.kind) && wanted.iter().any(|&n| worn_at(n).is_some())
}

/// Which side of the command a place is on, which its errors say.
#[derive(Clone, Copy)]
pub(crate) enum Side {
    Source,
    Target,
}

/// One thing with slots, and what they held when the command ran.
pub(crate) enum Holder {
    Block {
        world: WorldHandle,
        at: BlockPos,
        size: u8,
        held: Vec<(u8, Item)>,
    },
    Player {
        player: PlayerHandle,
        name: String,
        selected: u8,
        held: Vec<(u8, Item)>,
    },
    Mob {
        uuid: Uuid,
        kind: String,
        /// Empty when the command did not read them.
        worn: Vec<(EquipmentSlot, Item)>,
    },
}

impl Holder {
    /// The holders at a place. `read` is the equipment of mobs, by UUID.
    pub(crate) fn of(
        ctx: &mut Ctx,
        world: WorldHandle,
        place: &ItemPlace,
        side: Side,
        read: &[(Uuid, Vec<Tag>)],
    ) -> Result<Vec<Self>, Error> {
        match place {
            ItemPlace::Block(at) => Ok(Vec::from([Self::block(ctx, world, *at, side)?])),
            ItemPlace::Entities(entities) => entities
                .iter()
                .map(|entity| Self::entity(ctx, entity, read))
                .collect(),
        }
    }

    fn block(ctx: &mut Ctx, world: WorldHandle, at: BlockPos, side: Side) -> Result<Self, Error> {
        check_loaded(ctx, world, &[at.into()])?;
        let container = ctx.container(world, at).map_err(|_| {
            let BlockPos { x, y, z } = at;
            let side = match side {
                Side::Source => "Source",
                Side::Target => "Target",
            };
            Error::from(format!("{side} position {x}, {y}, {z} is not a container"))
        })?;
        Ok(Self::Block {
            world,
            at,
            size: container.size,
            held: container.slots,
        })
    }

    fn entity(ctx: &mut Ctx, entity: &Entity, read: &[(Uuid, Vec<Tag>)]) -> Result<Self, Error> {
        if let Some(player) = entity.player {
            return Ok(Self::Player {
                player,
                name: ctx.player_name(player)?,
                selected: ctx.held_slot(player)?,
                held: ctx.inventory(player)?,
            });
        }
        let worn = read.iter().find(|r| r.0 == entity.uuid);
        Ok(Self::Mob {
            uuid: entity.uuid,
            kind: entity.kind.clone(),
            worn: worn.map(|r| nbt::equipment(&r.1)).unwrap_or_default(),
        })
    }

    /// How a message names it: a player by name, a mob by type, a block as a block.
    pub(crate) fn name(&self) -> String {
        match self {
            Self::Block { .. } => String::from("block"),
            Self::Player { name, .. } => name.clone(),
            Self::Mob { kind, .. } => kind.clone(),
        }
    }

    /// Whether it has the slot with the number `number`.
    pub(crate) fn has(&self, number: u16) -> bool {
        match self {
            Self::Block { size, .. } => number < u16::from(*size),
            Self::Player { selected, .. } => window(number, *selected).is_some(),
            Self::Mob { kind, .. } => !bare(kind) && worn_at(number).is_some(),
        }
    }

    /// What the slot holds.
    pub(crate) fn get(&self, number: u16) -> Option<Item> {
        let at =
            |held: &[(u8, Item)], slot: u8| held.iter().find(|h| h.0 == slot).map(|h| h.1.clone());
        match self {
            Self::Block { held, .. } => at(held, u8::try_from(number).ok()?),
            Self::Player { selected, held, .. } => at(held, window(number, *selected)?),
            Self::Mob { worn, .. } => {
                let slot = worn_at(number)?;
                worn.iter().find(|w| w.0 == slot).map(|w| w.1.clone())
            }
        }
    }

    /// Changes slots that it has; `None` empties one.
    pub(crate) fn put(&self, ctx: &mut Ctx, changes: &[(u16, Option<Item>)]) -> Result<(), Error> {
        match self {
            Self::Block { world, at, .. } => {
                let slots: Vec<_> = changes
                    .iter()
                    .filter_map(|(n, item)| Some((u8::try_from(*n).ok()?, item.clone())))
                    .collect();
                if !slots.is_empty() {
                    ctx.set_container(*world, *at, &slots)?;
                }
            }
            Self::Player {
                player, selected, ..
            } => {
                for (number, item) in changes {
                    if let Some(slot) = window(*number, *selected) {
                        ctx.set_slot(*player, slot, item.as_ref())?;
                    }
                }
            }
            Self::Mob { uuid, .. } => {
                let slots: Vec<_> = changes
                    .iter()
                    .filter_map(|(n, item)| Some((worn_at(*n)?, item.clone())))
                    .collect();
                if !slots.is_empty() {
                    ctx.equip_any(*uuid, &slots)?;
                }
            }
        }
        Ok(())
    }
}
