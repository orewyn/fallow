//! The mobs that the part runs, by their type names, and what each is.

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use orewyn::chunks::mobs::{MobMind, MobRules, MobType, Mount};

use crate::animals::{
    ARMADILLO, AXOLOTL, BEE, CAT, CHICKEN, COW, FOX, GOAT, MOOSHROOM, OCELOT, PIG, POLAR_BEAR, RABBIT, SHEEP, WOLF, SNIFFER, DONKEY, HORSE, MULE,
};
use crate::behaviour::{
    Amphibian, AmphibianMind, Animal, CubeMind, DYES, FishMind, FlitMind, Mind, PorterMind, Sentry, SentryMind,
    SquidMind, Steed,
    Townsfolk, steed_mind,
};
use crate::foods::Foods;
use crate::golems::{IRON_GOLEM, SNOW_GOLEM};
use crate::monsters::{CREEPER, CUBE, HUSK, ZOMBIE};
use crate::rules::{self, BREEDING, SHEARED};

/// The item that saddles a mount, and what a mount of no values of its own moves and jumps at.
const SADDLE: &str = "minecraft:saddle";
const MOUNT_PACE: (f64, f64) = (0.225, 0.7);

/// The `max_health` of a fish, a squid and a bat.
const FISH_HEALTH: f32 = 3.0;
const SQUID_HEALTH: f32 = 10.0;
const BAT_HEALTH: f32 = 6.0;
/// The `max_health` of a copper golem.
const GOLEM_HEALTH: f32 = 12.0;
/// What a click waxes or scrapes a copper golem with.
const GOLEM_CLICKS: [&str; 8] = [
    "minecraft:honeycomb",
    "minecraft:wooden_axe",
    "minecraft:stone_axe",
    "minecraft:copper_axe",
    "minecraft:iron_axe",
    "minecraft:golden_axe",
    "minecraft:diamond_axe",
    "minecraft:netherite_axe",
];
const VILLAGER_HEALTH: f32 = 20.0;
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

/// Every type that the part runs, without `minecraft:`. Each has the plugin ID
/// `fallow:mobs/<name>`.
pub const KINDS: [(&str, Kind); 35] = [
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
    ("horse", Kind::Rides(HORSE)),
    ("husk", Kind::Walks(HUSK)),
    ("iron_golem", Kind::Watches(&IRON_GOLEM)),
    ("magma_cube", Kind::Cube { magma: true }),
    ("mooshroom", Kind::Walks(MOOSHROOM)),
    ("mule", Kind::Rides(MULE)),
    ("ocelot", Kind::Walks(OCELOT)),
    ("pig", Kind::Walks(PIG)),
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
            Self::Amphibious(kind) => Box::new(AmphibianMind::new(kind, seed)),
            Self::Rides(mount) => steed_mind(mount, seed),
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
        if let Self::Watches(sentry) = self {
            return MobType {
                health: sentry.body.health.map(|health| (health, health)),
                rules: MobRules {
                    shearing: rules::shearing(name),
                    ..MobRules::default()
                },
                clicks: sentry.clicks.iter().map(ToString::to_string).collect(),
                leashes: true,
                kind,
                ..MobType::default()
            };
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
                health: Some((health, health)),
                leashes: matches!(self, Self::Carries),
                clicks: match self {
                    Self::Carries => GOLEM_CLICKS.map(ToString::to_string).to_vec(),
                    _ => Vec::new(),
                },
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
            health: animal.health.map(|wild| (wild, tamed(wild))),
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
pub fn mob_types(is_on: impl Fn(&str) -> bool, foods: &Foods) -> Vec<MobType> {
    let run = KINDS.iter().filter(|(name, _)| is_on(name));
    let bodies = SHEARED.iter().filter(|name| !is_on(name));
    run.map(|(name, kind)| kind.mob_type(name, foods))
        .chain(bodies.map(|&name| MobType {
            kind: name.to_string(),
            rules: MobRules {
                shearing: rules::shearing(name),
                ..MobRules::default()
            },
            ..MobType::default()
        }))
        // A villager has no mind, but it can be hurt, which angers the iron golems.
        .chain(core::iter::once(MobType {
            kind: "villager".to_string(),
            health: Some((VILLAGER_HEALTH, VILLAGER_HEALTH)),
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
        let types = mob_types(|name| name == "wolf", &Foods::default());
        let taming = found(&types, "wolf").rules.taming.as_ref().expect("taming");
        assert_eq!(
            (&*taming.items, taming.one_in),
            (&["minecraft:bone".into()][..], 3)
        );
        let sheep = &found(&types, "sheep").rules;
        assert!(sheep.shearing.is_some() && sheep.breeding.is_none());
        assert!(types.iter().all(|t| t.rules.is_valid()));
    }

    #[test]
    fn a_cow_eats_and_follows_what_a_pack_adds_to_its_food() {
        let foods = Foods::read(|tag| {
            let added = ["minecraft:wheat".into(), "pack:clover".into()];
            Ok::<_, ()>(if tag == "minecraft:cow_food" {
                added.into()
            } else {
                Vec::new()
            })
        })
        .expect("the tags");
        let types = mob_types(|name| name == "cow", &foods);
        assert_eq!(
            found(&types, "cow").eats,
            ["minecraft:wheat", "pack:clover"]
        );
        assert_eq!(foods.items(COW.food), ["minecraft:wheat", "pack:clover"]);
    }
}
