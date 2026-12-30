//! The totem of undying. A death is decided without changing anything, so the totem is taken
//! and its effects are given in the next tick.

use orewyn::Uuid;
use orewyn::events::Savable;
use orewyn::prelude::*;

const TOTEM: &str = "minecraft:totem_of_undying";

/// The effects of a totem: their names, amplifiers and ticks.
const EFFECTS: [(&str, u8, i32); 3] = [
    ("minecraft:regeneration", 1, 900),
    ("minecraft:absorption", 1, 100),
    ("minecraft:fire_resistance", 0, 800),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Who {
    Player(PlayerHandle),
    Mob(Uuid),
}

#[derive(Debug, Clone, Copy)]
enum Hand {
    Main,
    Off,
}

/// Who the totems saved and have not yet paid for it.
#[derive(Debug, Default)]
pub struct Totems {
    saved: Vec<(Who, Hand)>,
}

impl Totems {
    /// Saves a dying player who holds a totem.
    pub fn player(&mut self, death: &PlayerDeath) -> Decisions<PlayerDeath> {
        let hands = [&death.main_hand, &death.off_hand].map(Option::as_deref);
        let who = Who::Player(death.player);
        self.save(who, hands, death.bypasses_invulnerability)
    }

    /// Saves a dying mob that holds a totem.
    pub fn mob(&mut self, death: &EntityDeath) -> Decisions<EntityDeath> {
        let hands = [&death.main_hand, &death.off_hand].map(Option::as_deref);
        let who = Who::Mob(death.entity.uuid);
        self.save(who, hands, death.bypasses_invulnerability)
    }

    /// Nothing protects from what bypasses invulnerability, such as the void and `/kill`.
    fn save<E: Savable>(
        &mut self,
        who: Who,
        hands: [Option<&str>; 2],
        bypasses_invulnerability: bool,
    ) -> Decisions<E> {
        if bypasses_invulnerability {
            return Decisions::new();
        }
        // A second death before the tick takes the totem of the other hand.
        let used = self.saved.iter().filter(|(of, _)| *of == who).count();
        let free = [Hand::Main, Hand::Off]
            .into_iter()
            .zip(hands)
            .filter(|(_, held)| *held == Some(TOTEM))
            .nth(used);
        let Some((hand, _)) = free else {
            return Decisions::new();
        };
        self.saved.push((who, hand));
        Decisions::new().cancel().set_health(1.0).set_totem(TOTEM)
    }

    /// Takes the used totems and gives their effects.
    pub fn tick(&mut self, ctx: &mut Ctx) {
        for (who, hand) in core::mem::take(&mut self.saved) {
            // Whoever left since the death has nothing to pay.
            let _ = match who {
                Who::Player(player) => pay_player(ctx, player, hand),
                Who::Mob(mob) => pay_mob(ctx, mob, hand),
            };
        }
    }
}

fn pay_player(ctx: &mut Ctx, player: PlayerHandle, hand: Hand) -> Result<(), Error> {
    take(ctx, player, hand)?;
    ctx.clear_effects(player)?;
    for (effect, amplifier, ticks) in EFFECTS {
        ctx.add_effect(player, effect, amplifier, ticks, true)?;
    }
    ctx.add_statistic(player, StatKind::Used, TOTEM, 1)?;
    // There is no such advancement where a server has its own tree.
    let _ = ctx.grant_criterion(player, "minecraft:adventure/totem_of_undying", "used_totem");
    Ok(())
}

/// Takes one totem from the hand, or from elsewhere if the player has moved it since.
fn take(ctx: &mut Ctx, player: PlayerHandle, hand: Hand) -> Result<(), Error> {
    let at = match hand {
        Hand::Main => slot::hotbar(ctx.held_slot(player)?),
        Hand::Off => slot::OFF_HAND,
    };
    let held = ctx.inventory(player)?.into_iter().find(|(i, _)| *i == at);
    match held {
        Some((_, item)) if item.id() == TOTEM => {
            let left = item.amount().saturating_sub(1);
            let left = (left > 0).then(|| item.count(left));
            ctx.set_slot(player, at, left.as_ref())
        }
        _ => ctx.take_items(player, TOTEM, 1).map(drop),
    }
}

/// An undead mob takes no regeneration: Orewyn gives a mob no effect that its type refuses.
fn pay_mob(ctx: &mut Ctx, mob: Uuid, hand: Hand) -> Result<(), Error> {
    let slot = match hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    };
    ctx.equip_any(mob, &[(slot, None)])?;
    ctx.clear_effects_any(mob)?;
    for (effect, amplifier, ticks) in EFFECTS {
        ctx.add_effect_any(mob, effect, amplifier, ticks, true)?;
    }
    Ok(())
}
