//! The mobs that the part runs, by their type names, and what each is.

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use orewyn::chunks::mobs::{MobMind, MobRules, MobType};

use crate::animals::{
    ARMADILLO, AXOLOTL, BEE, CAT, CHICKEN, COW, DOLPHIN, GOAT, MOOSHROOM, OCELOT, PIG, POLAR_BEAR,
    RABBIT, SHEEP, WOLF,
};
use crate::behaviour::{
    Amphibian, AmphibianMind, Animal, Diver, DiverMind, FishMind, FlitMind, Mind, SquidMind,
};
use crate::rules::{self, BREEDING, SHEARED};

/// The `max_health` of a fish, a squid and a bat.
const FISH_HEALTH: f32 = 3.0;
const SQUID_HEALTH: f32 = 10.0;
const BAT_HEALTH: f32 = 6.0;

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
    /// A bat.
    Flits,
    /// One that swims and walks, such as an axolotl.
    Amphibious(Amphibian),
    /// One that swims and breathes air, such as a dolphin.
    Dives(Diver),
}

/// Every type that the part runs, without `minecraft:`. Each has the plugin ID
/// `fallow:mobs/<name>`.
pub const KINDS: [(&str, Kind); 22] = [
    ("armadillo", Kind::Walks(ARMADILLO)),
    ("axolotl", Kind::Amphibious(AXOLOTL)),
    ("bat", Kind::Flits),
    ("bee", Kind::Walks(BEE)),
    ("cat", Kind::Walks(CAT)),
    ("chicken", Kind::Walks(CHICKEN)),
    ("cod", Kind::Fish),
    ("cow", Kind::Walks(COW)),
    ("dolphin", Kind::Dives(DOLPHIN)),
    ("glow_squid", Kind::Squid),
    ("goat", Kind::Walks(GOAT)),
    ("mooshroom", Kind::Walks(MOOSHROOM)),
    ("ocelot", Kind::Walks(OCELOT)),
    ("pig", Kind::Walks(PIG)),
    ("polar_bear", Kind::Walks(POLAR_BEAR)),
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
            Self::Flits => Box::new(FlitMind::new(seed)),
            Self::Amphibious(kind) => Box::new(AmphibianMind::new(kind, seed)),
            Self::Dives(kind) => Box::new(DiverMind::new(kind, seed)),
        }
    }

    /// What a mob provider answers for the type `name` of this kind: what feeds, hurts and
    /// leads it, and the rules of its body.
    #[must_use]
    pub fn mob_type(self, name: &str) -> MobType {
        let kind = name.to_string();
        match self {
            Self::Amphibious(amphibian) => return swimmer(amphibian, kind),
            Self::Dives(diver) => return dives(diver, kind),
            _ => {}
        }
        let Self::Walks(animal) = self else {
            let health = match self {
                Self::Fish => FISH_HEALTH,
                Self::Flits => BAT_HEALTH,
                _ => SQUID_HEALTH,
            };
            return MobType {
                kind,
                health: Some((health, health)),
                ..MobType::default()
            };
        };
        let mut forages = Vec::new();
        if animal.hive {
            forages.extend(animal.food.iter().map(ToString::to_string));
        }
        let tamed = |wild| animal.fights.map_or(wild, |f| f.tamed_health);
        MobType {
            kind,
            eats: animal.feeds.iter().map(ToString::to_string).collect(),
            health: animal.health.map(|wild| (wild, tamed(wild))),
            bite: animal.fights.map(|f| f.damage),
            rules: rules::of(animal, name),
            leashes: true,
            forages,
            ..MobType::default()
        }
    }
}

/// The [`MobType`] of an amphibian: it bites, breeds and is led.
fn swimmer(amphibian: Amphibian, kind: String) -> MobType {
    MobType {
        kind,
        eats: amphibian.food.iter().map(ToString::to_string).collect(),
        health: Some((amphibian.health, amphibian.health)),
        bite: Some(amphibian.damage),
        rules: MobRules {
            breeding: Some(BREEDING),
            ..MobRules::default()
        },
        leashes: true,
        ..MobType::default()
    }
}

/// The [`MobType`] of a diver: it bites, is led, eats from a hand and plays with items.
fn dives(diver: Diver, kind: String) -> MobType {
    MobType {
        kind,
        health: Some((diver.health, diver.health)),
        bite: Some(diver.damage),
        leashes: true,
        wants: diver.toys.iter().map(ToString::to_string).collect(),
        clicks: diver.food.iter().map(ToString::to_string).collect(),
        ..MobType::default()
    }
}

/// What a mob provider answers for `types`: each mob of [`KINDS`] that `is_on`, and the rule
/// of what shears take from each other type that has one, whether or not its mind is on.
#[must_use]
pub fn mob_types(is_on: impl Fn(&str) -> bool) -> Vec<MobType> {
    let run = KINDS.iter().filter(|(name, _)| is_on(name));
    let bodies = SHEARED.iter().filter(|name| !is_on(name));
    run.map(|(name, kind)| kind.mob_type(name))
        .chain(bodies.map(|&name| MobType {
            kind: name.to_string(),
            rules: MobRules {
                shearing: rules::shearing(name),
                ..MobRules::default()
            },
            ..MobType::default()
        }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found<'a>(types: &'a [MobType], kind: &str) -> &'a MobType {
        types.iter().find(|t| t.kind == kind).expect("the type")
    }

    #[test]
    fn a_bone_tames_a_wolf_once_in_three_and_a_mob_that_is_off_keeps_its_wool() {
        let types = mob_types(|name| name == "wolf");
        let taming = found(&types, "wolf").rules.taming.as_ref().expect("taming");
        assert_eq!(
            (&*taming.items, taming.one_in),
            (&["minecraft:bone".into()][..], 3)
        );
        let sheep = &found(&types, "sheep").rules;
        assert!(sheep.shearing.is_some() && sheep.breeding.is_none());
        assert!(types.iter().all(|t| t.rules.is_valid()));
    }
}
