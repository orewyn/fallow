//! The list of the types that the part runs.

use super::{
    ARMADILLO, AXOLOTL, BEE, CAT, CHICKEN, COW, CREEPER, DONKEY, FOX, GOAT, HOGLIN, HORSE, HUSK,
    IRON_GOLEM, Kind, MOOSHROOM, MULE, OCELOT, PIG, PIGLIN, PIGLIN_BRUTE, POLAR_BEAR, RABBIT,
    SHEEP, SNIFFER, SNOW_GOLEM, WOLF, ZOMBIE,
};

/// Every type that the part runs, without `minecraft:`. Each has the plugin ID
/// `fallow:mobs/<name>`.
pub const KINDS: [(&str, Kind); 38] = [
    ("armadillo", Kind::Walks(ARMADILLO)),
    ("axolotl", Kind::Amphibious(AXOLOTL)),
    ("bat", Kind::Flits),
    ("bee", Kind::Walks(BEE)),
    ("cat", Kind::Walks(CAT)),
    ("chicken", Kind::Walks(CHICKEN)),
    ("cod", Kind::Fish { school: 8 }),
    ("copper_golem", Kind::Carries),
    ("cow", Kind::Walks(COW)),
    ("creeper", Kind::Walks(CREEPER)),
    ("fox", Kind::Walks(FOX)),
    ("donkey", Kind::Rides(DONKEY)),
    ("glow_squid", Kind::Squid),
    ("goat", Kind::Walks(GOAT)),
    ("hoglin", Kind::Walks(HOGLIN)),
    ("horse", Kind::Rides(HORSE)),
    ("husk", Kind::Walks(HUSK)),
    ("iron_golem", Kind::Watches(&IRON_GOLEM)),
    ("magma_cube", Kind::Cube { magma: true }),
    ("mooshroom", Kind::Walks(MOOSHROOM)),
    ("mule", Kind::Rides(MULE)),
    ("ocelot", Kind::Walks(OCELOT)),
    ("pig", Kind::Walks(PIG)),
    ("piglin", Kind::Walks(PIGLIN)),
    ("piglin_brute", Kind::Walks(PIGLIN_BRUTE)),
    ("polar_bear", Kind::Walks(POLAR_BEAR)),
    ("pufferfish", Kind::Puffs),
    ("rabbit", Kind::Walks(RABBIT)),
    ("salmon", Kind::Fish { school: 5 }),
    ("sheep", Kind::Walks(SHEEP)),
    ("slime", Kind::Cube { magma: false }),
    ("sniffer", Kind::Walks(SNIFFER)),
    ("snow_golem", Kind::Watches(&SNOW_GOLEM)),
    ("squid", Kind::Squid),
    ("tropical_fish", Kind::Fish { school: 8 }),
    ("villager", Kind::Villager),
    ("wolf", Kind::Walks(WOLF)),
    ("zombie", Kind::Walks(ZOMBIE)),
];

/// Whether the mob of type `name` has a mind here that is off. It is still in a batch when
/// shears or a brush take from it, and must be left alone.
pub fn is_off(name: &str, is_on: impl Fn(&str) -> bool) -> bool {
    !is_on(name) && KINDS.iter().any(|(kind, _)| *kind == name)
}
