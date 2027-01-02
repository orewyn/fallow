//! The shots of monsters that a player sends back.

use fallow_mobs::Kind;
use orewyn::prelude::*;

use super::switched_on;

/// A monster that shoots dies of its own shot when a player hits it back.
pub(super) fn turned_back(ctx: &mut Ctx, hit: &EntityDamage) -> Decisions<EntityDamage> {
    let turned = hit.attacker.is_some() && hit.kind == "minecraft:fireball";
    match Kind::of(&hit.entity.kind) {
        Some(Kind::Floats(floater))
            if turned && switched_on(&ctx.running_plugins(), &hit.entity.kind) =>
        {
            Decisions::new().set_damage(floater.turned_back)
        }
        _ => Decisions::new(),
    }
}
