//! The types of the mobs that are no animal: amphibians and mounts.

use alloc::string::{String, ToString};

use orewyn::chunks::mobs::{Breeding, Laying, MobRules, MobType, Mount};

use super::{MOUNT_PACE, SADDLE, health};
use crate::behaviour::{Amphibian, Sentry, Steed};
use crate::foods::Foods;
use crate::rules::{self, BREEDING};

/// The [`MobType`] of an amphibian: it bites, breeds and is led.
pub(super) fn swimmer(amphibian: Amphibian, kind: String, foods: &Foods) -> MobType {
    // A breeding that drops air gives no baby: one of the two carries an egg.
    let breeding = Breeding {
        item: amphibian.nests.then(|| "minecraft:air".to_string()),
        ..BREEDING
    };
    MobType {
        kind,
        eats: foods.items(amphibian.food),
        health: Some(health(amphibian.health)),
        bite: (amphibian.damage > 0.0).then_some(amphibian.damage),
        rules: MobRules {
            breeding: Some(breeding),
            laying: amphibian.nests.then(|| Laying {
                table: "minecraft:gameplay/turtle_grow".to_string(),
                sound: String::new(),
            }),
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
