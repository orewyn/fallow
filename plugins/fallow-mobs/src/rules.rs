//! The rules of the bodies of vanilla 26.4.1's mobs: how they breed, are tamed, sheared and
//! brushed, graze and lay. Orewyn keeps the bodies, and does what these say.

use alloc::string::ToString;
use alloc::vec::Vec;

use orewyn::chunks::mobs::{
    Breeding, Brushing, GearSlot, Grazing, Healing, Laying, MobRules, Shearing, SpawnGear, Taming,
    Worn,
};

use crate::behaviour::Animal;
use crate::foods::Foods;

/// How every animal here breeds: 30 seconds in love, 5 minutes of rest and a baby that is
/// grown after 20 minutes.
pub const BREEDING: Breeding = Breeding {
    love: 600,
    rest: 6_000,
    growth: 24_000,
    experience: [1, 7],
    item: None,
};

/// What a sheep gets from a bite of grass.
pub const GRAZING: Grazing = Grazing {
    plants: true,
    turf: true,
    growth: 60,
    regrows: true,
};

/// One use of its item in this many tames a mob.
const TAMES_ONE_IN: u32 = 3;

/// The types that shears take something from, without `minecraft:`.
pub const SHEARED: [&str; 6] = [
    "bogged",
    "copper_golem",
    "mooshroom",
    "sheep",
    "snow_golem",
    "sulfur_cube",
];

/// What shears take from the type `name`; `None` for one that they take nothing from.
#[must_use]
pub fn shearing(name: &str) -> Option<Shearing> {
    // A sulfur cube holds a block in its body, and the antenna of a copper golem, which
    // may wear a poppy, is its saddle slot.
    let worn = match name {
        "sulfur_cube" => Some((GearSlot::Body, None)),
        "copper_golem" => Some((GearSlot::Saddle, Some("minecraft:poppy".to_string()))),
        _ => None,
    };
    SHEARED.contains(&name).then(|| Shearing {
        table: ["minecraft:shearing/", name].concat(),
        becomes: (name == "mooshroom").then(|| "cow".to_string()),
        worn: worn.map(|(slot, item)| Worn { slot, item }),
    })
}

/// The types that a brush takes something from, without `minecraft:`.
pub(crate) const BRUSHED: [&str; 1] = ["armadillo"];

/// What a brush takes from the type `name`; `None` for one that it takes nothing from.
#[must_use]
pub fn brushing(name: &str) -> Option<Brushing> {
    BRUSHED.contains(&name).then(|| Brushing {
        item: "minecraft:armadillo_scute".to_string(),
        sound: "entity.armadillo.brush".to_string(),
        wear: 16,
    })
}

/// What the type `name` lays when its mind says so; `None` for one that lays nothing.
#[must_use]
pub fn laying(name: &str) -> Option<Laying> {
    let (table, sound) = match name {
        "armadillo" => ("armadillo_shed", "entity.armadillo.scute_drop"),
        "cat" => ("cat_morning_gift", ""),
        "chicken" => ("chicken_lay", "entity.chicken.egg"),
        "sniffer" => ("sniffer_digging", "entity.sniffer.drop_seed"),
        _ => return None,
    };
    Some(Laying {
        table: ["minecraft:gameplay/", table].concat(),
        sound: sound.to_string(),
    })
}

/// The rules of the animal `animal` of the type `name`.
pub(crate) fn of(animal: Animal, name: &str, foods: &Foods) -> MobRules {
    MobRules {
        breeding: Some(BREEDING),
        taming: animal.tamed_by.map(|tames| Taming {
            items: foods.items(tames.items),
            one_in: TAMES_ONE_IN,
            trusts: tames.trusts,
        }),
        // A kitten belongs to the owner of its parents.
        wild_young: false,
        shearing: shearing(name),
        brushing: brushing(name),
        grazing: animal.grazes.then_some(GRAZING),
        laying: (animal.lays || animal.digs || animal.tamed_by.is_some_and(|t| t.gifts))
            .then(|| laying(name))
            .flatten(),
        gear: animal.wild.map_or_else(Vec::new, |w| {
            w.gear
                .iter()
                .map(|&(item, one_in)| SpawnGear {
                    slot: GearSlot::MainHand,
                    item: item.to_string(),
                    one_in,
                })
                .collect()
        }),
        healing: animal.tamed_by.map_or_else(Vec::new, |tames| {
            let healing = tames.healing.iter().map(|&(item, health)| Healing {
                item: item.to_string(),
                health,
            });
            healing.collect()
        }),
        tamed_food: false,
        armor: None,
    }
}
