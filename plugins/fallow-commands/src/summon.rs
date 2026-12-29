//! `/summon`, for mobs and lightning bolts, with vanilla's messages.

use alloc::format;

use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

/// Whether vanilla lets an entity be summoned at `at`.
fn spawnable(at: Vec3) -> bool {
    let within = |v: f64, limit: f64| v >= -limit && v < limit;
    within(at.x, 30_000_000.0) && within(at.y, 20_000_000.0) && within(at.z, 30_000_000.0)
}

/// The English name of an entity type from its ID, which is its name for every mob.
fn title(kind: &str) -> String {
    let words = kind.split('_').map(|word| {
        let mut letters = word.chars();
        let first = letters.next().map(|c| c.to_ascii_uppercase());
        first.into_iter().chain(letters).collect::<String>()
    });
    words.collect::<Vec<_>>().join(" ")
}

/// `/summon <entity> [pos] [data]` in the world `world`. `data` is SNBT.
///
/// # Errors
///
/// When the position is outside the world, the data is no compound, or the entity is no
/// mob and no lightning bolt.
pub fn summon(
    ctx: &mut Ctx,
    world: &str,
    entity: &str,
    at: Vec3,
    data: Option<&str>,
) -> Result<Text, Error> {
    if !spawnable(at) {
        return Err(Error::new("Invalid position for summon"));
    }
    let kind = entity.strip_prefix("minecraft:").unwrap_or(entity);
    let data = match data.map(|d| ctx.parse_snbt(d)) {
        None => None,
        Some(Ok(Tag::Compound(data))) => Some(data),
        Some(_) => return Err(Error::new("Invalid data")),
    };
    let handle = ctx.world(world)?;
    if kind == "lightning_bolt" {
        if data.is_some() {
            return Err(Error::new(
                "Unable to summon entity: its data is not supported",
            ));
        }
        ctx.strike_lightning(handle, at, false)?;
    } else {
        ctx.summon(handle, kind, at, 0.0, data.as_ref())
            .map_err(|_| Error::new("Unable to summon entity"))?;
    }
    let name = title(kind);
    Ok(Text::plain(format!("Summoned new {name}")))
}
