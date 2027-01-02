//! The mobs that the part runs, by their type names, and what each is.

use alloc::boxed::Box;
use alloc::string::ToString;
use alloc::vec::Vec;

use orewyn::chunks::mobs::{MobHealth, MobMind, MobRules, MobType};

use crate::animals::{
    ARMADILLO, AXOLOTL, BEE, CAT, CHICKEN, COW, DONKEY, FOX, GOAT, HORSE, MOOSHROOM, MULE, OCELOT,
    PIG, POLAR_BEAR, RABBIT, SHEEP, SNIFFER, WOLF,
};
use crate::behaviour::{
    Amphibian, AmphibianMind, Animal, CubeMind, DYES, FishMind, FlitMind, FloatMind, Floater, Mind,
    PorterMind, Sentry, SentryMind, SquidMind, Steed, Townsfolk, steed_mind,
};
use crate::foods::Foods;
use crate::golems::{IRON_GOLEM, SNOW_GOLEM};
use crate::handwork::{self, GOLEM_CLICKS};
use crate::monsters::{BLAZE, CREEPER, CUBE, GHAST, HUSK, ZOMBIE};
use crate::rules::{self, BRUSHED, SHEARED};

mod list;
mod shapes;

/// The health of a type that is no stronger when tamed.
const fn health(most: f32) -> MobHealth {
    MobHealth {
        wild: most,
        tamed: most,
    }
}

/// The item that saddles a mount, and what a mount of no values of its own moves and jumps at.
const SADDLE: &str = "minecraft:saddle";
const MOUNT_PACE: (f64, f64) = (0.225, 0.7);

/// The `max_health` of a fish, a squid and a bat.
const FISH_HEALTH: f32 = 3.0;
const SQUID_HEALTH: f32 = 10.0;
const BAT_HEALTH: f32 = 6.0;
/// The `max_health` of a copper golem.
const GOLEM_HEALTH: f32 = 12.0;
const VILLAGER_HEALTH: f32 = 20.0;
/// The `max_health` and `attack_damage` of the smallest slime or magma cube. The instance
/// works out those of the larger ones.
const CUBE_HEALTH: f32 = 1.0;
const CUBE_DAMAGE: f32 = 1.0;

/// What moves a type of mob.
#[derive(Debug, Clone, Copy)]
pub enum Kind {
    /// A mob that walks and chooses by goals: an animal, a zombie or a creeper.
    Walks(Animal),
    /// A cod, salmon or tropical fish, which swims in schools. [`Schools`](crate::Schools)
    /// keeps them.
    Fish {
        /// The most fish of one school, the leader among them.
        school: usize,
    },
    /// A pufferfish, which puffs up and stings.
    Puffs,
    /// A squid or glow squid.
    ///
    /// `ponytail:` no baby squids and no lead. Upgrade path: a pull of the lead in the mind.
    Squid,
    /// A bat.
    Flits,
    /// A monster that floats and shoots, such as a ghast.
    Floats(&'static Floater),
    /// One that swims and walks, such as an axolotl.
    Amphibious(Amphibian),
    /// A horse, donkey or mule: an animal that is tamed by riding.
    Rides(Steed),
    /// A copper golem, whose errands [`Porters`](crate::Porters) runs.
    Carries,
    /// A mob that keeps watch: a golem.
    Watches(&'static Sentry),
    /// A slime, or a magma cube when `magma`.
    Cube {
        /// It is a magma cube.
        magma: bool,
    },
    /// A villager, which lives by the time of day. A [`Village`](crate::Village) gives it its
    /// bed, its bell and the hour; a mind of its own only walks about and flees.
    Villager,
}

pub use list::{KINDS, is_off};
use shapes::{floating, monster, mount_type, swimmer, watcher};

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
    /// `foods` says what the tags of the food hold.
    #[must_use]
    pub fn mind(self, seed: u64, foods: &Foods) -> Box<dyn MobMind> {
        match self {
            Self::Walks(animal) => Box::new(Mind::new(animal, seed, foods)),
            Self::Fish { .. } => Box::new(FishMind::new(seed)),
            Self::Puffs => Box::new(FishMind::puffing(seed)),
            Self::Squid => Box::new(SquidMind::new(seed)),
            Self::Flits => Box::new(FlitMind::new(seed)),
            Self::Floats(&floater) => Box::new(FloatMind::new(floater, seed)),
            Self::Amphibious(kind) => Box::new(AmphibianMind::new(kind, seed)),
            Self::Rides(mount) => steed_mind(&mount, seed),
            Self::Carries => Box::new(PorterMind::new(seed)),
            Self::Watches(&sentry) => Box::new(SentryMind::new(sentry, seed)),
            Self::Cube { magma } => Box::new(CubeMind::new(magma, seed)),
            Self::Villager => Box::new(Townsfolk::new(crate::village::DANGERS, seed)),
        }
    }

    /// What a mob provider answers for the type `name` of this kind: what feeds, hurts and
    /// leads it, and the rules of its body.
    #[must_use]
    pub fn mob_type(self, name: &str, foods: &Foods) -> MobType {
        let kind = name.to_string();
        if let Self::Amphibious(amphibian) = self {
            return swimmer(amphibian, kind);
        }
        if let Self::Rides(mount) = self {
            return mount_type(&mount, name);
        }
        if let Self::Cube { .. } = self {
            return MobType {
                kind,
                health: Some(health(CUBE_HEALTH)),
                bite: Some(CUBE_DAMAGE),
                monster: Some(CUBE),
                ..MobType::default()
            };
        }
        if let Self::Floats(floater) = self {
            return floating(floater, kind);
        }
        if let Self::Watches(sentry) = self {
            return watcher(sentry, name);
        }
        let Self::Walks(animal) = self else {
            let health = match self {
                Self::Fish { .. } | Self::Puffs => FISH_HEALTH,
                Self::Flits => BAT_HEALTH,
                Self::Carries => GOLEM_HEALTH,
                Self::Villager => VILLAGER_HEALTH,
                _ => SQUID_HEALTH,
            };
            return MobType {
                kind,
                health: Some(self::health(health)),
                leashes: matches!(self, Self::Carries),
                clicks: match self {
                    Self::Carries => GOLEM_CLICKS.map(ToString::to_string).to_vec(),
                    _ => Vec::new(),
                },
                // Shears take the poppy of a copper golem.
                rules: MobRules {
                    shearing: rules::shearing(name),
                    ..MobRules::default()
                },
                ..MobType::default()
            };
        };
        if let Some(hostile) = animal.hostile {
            return monster(&animal, hostile, kind);
        }
        let mut forages = Vec::new();
        if animal.hive {
            forages = foods.items(animal.food);
        }
        let mut wants = Vec::new();
        if let Some(wild) = animal.wild {
            forages.extend(wild.bushes.iter().map(ToString::to_string));
            wants.extend(wild.finds.iter().map(ToString::to_string));
        }
        let tamed = |wild| animal.fights.map_or(wild, |f| f.tamed_health);
        MobType {
            kind,
            eats: foods.items(animal.feeds),
            health: animal.health.map(|wild| MobHealth {
                wild,
                tamed: tamed(wild),
            }),
            bite: animal.fights.map(|f| f.damage),
            rules: rules::of(animal, name, foods),
            leashes: true,
            clicks: match animal.tamed_by {
                Some(t) if t.collar => DYES.map(|d| ["minecraft:", d, "_dye"].concat()).into(),
                _ => Vec::new(),
            },
            forages,
            wants,
            ..MobType::default()
        }
    }
}

/// What a mob provider answers for `types`: each mob of [`KINDS`] that `is_on`, and the rules
/// of what shears and a brush take from each other type that has one, whether or not its mind
/// is on. A sulfur cube has no mind, and only here answers clicks.
#[must_use]
pub fn mob_types(is_on: impl Fn(&str) -> bool, foods: &Foods) -> Vec<MobType> {
    let run = KINDS.iter().filter(|(name, _)| is_on(name));
    let runs = |name: &str| !is_off(name, &is_on) && KINDS.iter().any(|(kind, _)| *kind == name);
    let bodies = SHEARED.iter().chain(&BRUSHED).filter(|name| !runs(name));
    run.map(|(name, kind)| {
        let mut run = kind.mob_type(name, foods);
        let taken = handwork::clicks(name).iter().map(ToString::to_string);
        run.clicks.extend(taken);
        run
    })
    .chain(bodies.map(|&name| MobType {
        kind: name.to_string(),
        rules: MobRules {
            shearing: rules::shearing(name),
            brushing: rules::brushing(name),
            ..MobRules::default()
        },
        clicks: if name == handwork::CUBE {
            handwork::clicks(name)
                .iter()
                .map(ToString::to_string)
                .collect()
        } else {
            Vec::new()
        },
        ..MobType::default()
    }))
    // A villager has no mind, but it can be hurt, which angers the iron golems.
    .chain(core::iter::once(MobType {
        kind: "villager".to_string(),
        health: Some(health(VILLAGER_HEALTH)),
        ..MobType::default()
    }))
    .collect()
}

#[cfg(test)]
mod tests;
