//! The types of the mobs that are no animal: amphibians and mounts.

use alloc::string::{String, ToString};

use orewyn::chunks::mobs::{MobRules, MobType, Mount};

use super::{MOUNT_PACE, SADDLE, health};
use crate::behaviour::{Amphibian, Animal, Floater, Hostile, Sentry, Steed};
use crate::rules::{self, BREEDING};

/// The [`MobType`] of an amphibian: it bites, breeds and is led.
pub(super) fn swimmer(amphibian: Amphibian, kind: String) -> MobType {
    MobType {
        kind,
        eats: amphibian.food.iter().map(ToString::to_string).collect(),
        health: Some(health(amphibian.health)),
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
pub(super) fn mount_type(of: &Steed, name: &str) -> MobType {
    let (speed, jump) = of.pace.unwrap_or(MOUNT_PACE);
    let strings = |items: &[&str]| items.iter().map(ToString::to_string).collect();
    MobType {
        kind: name.to_string(),
        eats: strings(of.animal.feeds),
        health: of.animal.health.map(health),
        rules: MobRules {
            breeding: (!of.crosses.is_empty()).then_some(BREEDING),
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

/// What a mob provider answers for the type `name` of a mob that watches over a place.
pub(super) fn watcher(sentry: &Sentry, name: &str) -> MobType {
    MobType {
        health: sentry.body.health.map(health),
        rules: MobRules {
            shearing: rules::shearing(name),
            ..MobRules::default()
        },
        clicks: sentry.clicks.iter().map(ToString::to_string).collect(),
        leashes: true,
        kind: name.to_string(),
        ..MobType::default()
    }
}

/// What a mob provider answers for a monster that floats.
pub(super) fn floating(floater: &Floater, kind: String) -> MobType {
    MobType {
        kind,
        health: Some(health(floater.health)),
        monster: Some(floater.monster),
        ..MobType::default()
    }
}

/// What a mob provider answers for an animal that goes for players on sight.
pub(super) fn monster(animal: &Animal, hostile: &Hostile, kind: String) -> MobType {
    MobType {
        kind,
        health: animal.health.map(health),
        bite: animal.fights.map(|f| f.damage),
        monster: Some(hostile.monster),
        swells: hostile.swells.is_some(),
        ..MobType::default()
    }
}
