//! The mobs that the part runs, by their type names, and what each is.

use alloc::boxed::Box;
use alloc::string::ToString;
use alloc::vec::Vec;

use orewyn::chunks::mobs::{MobMind, MobRules, MobType, Mount};

use crate::animals::{
    ARMADILLO, BEE, CAT, CHICKEN, COW, DONKEY, GOAT, HORSE, MOOSHROOM, MULE, OCELOT, PIG,
    POLAR_BEAR, RABBIT, SHEEP, WOLF,
};
use crate::behaviour::{Animal, CubeMind, FishMind, FlitMind, Mind, SquidMind, Steed, steed_mind};
use crate::monsters::{CREEPER, CUBE, ZOMBIE};
use crate::rules::{self, SHEARED};

/// The item that saddles a mount, and what a mount of no values of its own moves and jumps at.
const SADDLE: &str = "minecraft:saddle";
const MOUNT_PACE: (f64, f64) = (0.225, 0.7);

/// The `max_health` of a fish, a squid and a bat.
const FISH_HEALTH: f32 = 3.0;
const SQUID_HEALTH: f32 = 10.0;
const BAT_HEALTH: f32 = 6.0;
/// The `max_health` and `attack_damage` of the smallest slime or magma cube. The instance
/// works out those of the larger ones.
const CUBE_HEALTH: f32 = 1.0;
const CUBE_DAMAGE: f32 = 1.0;

/// What moves a type of mob.
#[derive(Debug, Clone, Copy)]
pub enum Kind {
    /// A mob that walks and chooses by goals: an animal, a zombie or a creeper.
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
    /// A horse, donkey or mule: an animal that is tamed by riding.
    Rides(Steed),
    /// A slime, or a magma cube when `magma`.
    Cube {
        /// It is a magma cube.
        magma: bool,
    },
}

/// Every type that the part runs, without `minecraft:`. Each has the plugin ID
/// `fallow:mobs/<name>`.
pub const KINDS: [(&str, Kind); 27] = [
    ("armadillo", Kind::Walks(ARMADILLO)),
    ("bat", Kind::Flits),
    ("bee", Kind::Walks(BEE)),
    ("cat", Kind::Walks(CAT)),
    ("chicken", Kind::Walks(CHICKEN)),
    ("cod", Kind::Fish),
    ("cow", Kind::Walks(COW)),
    ("creeper", Kind::Walks(CREEPER)),
    ("donkey", Kind::Rides(DONKEY)),
    ("glow_squid", Kind::Squid),
    ("goat", Kind::Walks(GOAT)),
    ("horse", Kind::Rides(HORSE)),
    ("magma_cube", Kind::Cube { magma: true }),
    ("mooshroom", Kind::Walks(MOOSHROOM)),
    ("mule", Kind::Rides(MULE)),
    ("ocelot", Kind::Walks(OCELOT)),
    ("pig", Kind::Walks(PIG)),
    ("polar_bear", Kind::Walks(POLAR_BEAR)),
    ("pufferfish", Kind::Fish),
    ("rabbit", Kind::Walks(RABBIT)),
    ("salmon", Kind::Fish),
    ("sheep", Kind::Walks(SHEEP)),
    ("slime", Kind::Cube { magma: false }),
    ("squid", Kind::Squid),
    ("tropical_fish", Kind::Fish),
    ("wolf", Kind::Walks(WOLF)),
    ("zombie", Kind::Walks(ZOMBIE)),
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
            Self::Rides(mount) => steed_mind(mount, seed),
            Self::Cube { magma } => Box::new(CubeMind::new(magma, seed)),
        }
    }

    /// What a mob provider answers for the type `name` of this kind: what feeds, hurts and
    /// leads it, and the rules of its body.
    #[must_use]
    pub fn mob_type(self, name: &str) -> MobType {
        let kind = name.to_string();
        if let Self::Rides(mount) = self {
            return mount_type(mount, name);
        }
        if let Self::Cube { .. } = self {
            return MobType {
                kind,
                health: Some((CUBE_HEALTH, CUBE_HEALTH)),
                bite: Some(CUBE_DAMAGE),
                monster: Some(CUBE),
                ..MobType::default()
            };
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
        if let Some(hostile) = animal.hostile {
            return MobType {
                kind,
                health: animal.health.map(|health| (health, health)),
                bite: animal.fights.map(|f| f.damage),
                monster: Some(hostile.monster),
                swells: hostile.swells.is_some(),
                ..MobType::default()
            };
        }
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

/// What a mob provider answers for the type `name` of a mount.
fn mount_type(of: Steed, name: &str) -> MobType {
    let (speed, jump) = of.pace.unwrap_or(MOUNT_PACE);
    let strings = |items: &[&str]| items.iter().map(ToString::to_string).collect();
    MobType {
        kind: name.to_string(),
        eats: strings(of.animal.feeds),
        health: of.animal.health.map(|most| (most, most)),
        rules: MobRules {
            breeding: (!of.crosses.is_empty()).then_some(rules::BREEDING),
            // A foal has no owner until a rider tames it.
            wild_young: true,
            ..MobRules::default()
        },
        leashes: true,
        mount: Some(Mount {
            seats: 1,
            saddle: Some(SADDLE.to_string()),
            speed,
            jump,
            breaks_in: true,
            wears: strings(of.wears),
            chest: of.chest,
            ..Mount::default()
        }),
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
