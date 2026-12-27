//! The mobs that the part runs, by their type names, and what each is.

use alloc::boxed::Box;
use alloc::string::ToString;

use orewyn::chunks::mobs::{MobMind, MobType};

use crate::animals::{
    ARMADILLO, CHICKEN, COW, GOAT, MOOSHROOM, PIG, RABBIT, SHEEP, WOLF,
};
use crate::behaviour::{Animal, FishMind, Mind, SquidMind};

/// The `max_health` of a fish and of a squid.
const FISH_HEALTH: f32 = 3.0;
const SQUID_HEALTH: f32 = 10.0;

/// What moves a type of mob.
#[derive(Debug, Clone, Copy)]
pub enum Kind {
    /// An animal that walks and chooses by goals.
    Walks(Animal),
    /// A cod, salmon, tropical fish or pufferfish.
    ///
    /// `ponytail:` no schools and no puffing up. Upgrade path: both need the others near it.
    Fish,
    /// A squid or glow squid.
    ///
    /// `ponytail:` no baby squids and no lead. Upgrade path: a pull of the lead in the mind.
    Squid,
}

/// Every type that the part runs, without `minecraft:`. Each has the plugin ID
/// `fallow:mobs/<name>`.
pub const KINDS: [(&str, Kind); 15] = [
    ("armadillo", Kind::Walks(ARMADILLO)),
    ("chicken", Kind::Walks(CHICKEN)),
    ("cod", Kind::Fish),
    ("cow", Kind::Walks(COW)),
    ("glow_squid", Kind::Squid),
    ("goat", Kind::Walks(GOAT)),
    ("mooshroom", Kind::Walks(MOOSHROOM)),
    ("pig", Kind::Walks(PIG)),
    ("pufferfish", Kind::Fish),
    ("rabbit", Kind::Walks(RABBIT)),
    ("salmon", Kind::Fish),
    ("sheep", Kind::Walks(SHEEP)),
    ("squid", Kind::Squid),
    ("tropical_fish", Kind::Fish),
    ("wolf", Kind::Walks(WOLF)),
];

impl Kind {
    /// The kind of the type `name`; `None` for one that the part does not run.
    #[must_use]
    pub fn of(name: &str) -> Option<Self> {
        KINDS
            .iter()
            .find(|(known, _)| *known == name)
            .map(|&(_, kind)| kind)
    }

    /// The mind of a new mob of this kind. Mobs with other seeds choose otherwise.
    #[must_use]
    pub fn mind(self, seed: u64) -> Box<dyn MobMind> {
        match self {
            Self::Walks(animal) => Box::new(Mind::new(animal, seed)),
            Self::Fish => Box::new(FishMind::new(seed)),
            Self::Squid => Box::new(SquidMind::new(seed)),
        }
    }

    /// What a mob provider answers for the type `name` of this kind: what feeds, tames,
    /// hurts and leads it.
    #[must_use]
    pub fn mob_type(self, name: &str) -> MobType {
        let kind = name.to_string();
        let Self::Walks(animal) = self else {
            let health = if matches!(self, Self::Fish) {
                FISH_HEALTH
            } else {
                SQUID_HEALTH
            };
            return MobType {
                kind,
                health: Some((health, health)),
                ..MobType::default()
            };
        };
        let tamed = |wild| animal.fights.map_or(wild, |f| f.tamed_health);
        MobType {
            kind,
            eats: animal.feeds.iter().map(ToString::to_string).collect(),
            health: animal.health.map(|wild| (wild, tamed(wild))),
            bite: animal.fights.map(|f| f.damage),
            tamed_by: animal.tamed_by.map(ToString::to_string),
            leashes: true,
            ..MobType::default()
        }
    }
}
