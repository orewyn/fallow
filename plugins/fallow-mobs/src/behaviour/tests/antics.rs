//! What one with genes does of its own: its meals, rolls, sneezes and naps.

use alloc::vec::Vec;

use orewyn::chunks::mobs::{MobAction, MobLooks, MobSenses, MobStack};

use super::{ANIMAL, Animal, Floor, Mind, MobMind, alone};

const PANDA: Animal = Animal {
    idles: Some(&["minecraft:bamboo"]),
    ..ANIMAL
};

fn on(keys: &[&str], on: bool) -> MobLooks {
    let keys = keys.iter();
    keys.fold(MobLooks::default(), |looks, key| looks.flag(key, on))
}

fn actions<'a>(ticks: u32, at: impl Fn(u32) -> MobSenses<'a>) -> Vec<MobAction> {
    let mut mind = Mind::new(PANDA, 7);
    let mut floor = Floor::default();
    (0..ticks).map(|t| mind.tick(at(t), &mut floor)).collect()
}

#[test]
fn it_sits_down_to_eat_what_it_holds_and_gets_up() {
    let bamboo = MobStack {
        item: "minecraft:bamboo".into(),
        count: 1,
    };
    let meal = actions(300, |_| MobSenses {
        held: Some(&bamboo),
        ..alone()
    });

    assert_eq!(meal[0].looks, on(&["sitting", "eating"], true));
    let up = on(&["sitting", "eating"], false);
    let end = meal.iter().position(|a| a.looks == up).expect("an end");
    assert!(end > 80, "{end}");
    assert_eq!(meal[end].throw_item, None);
}

#[test]
fn it_drops_its_food_when_it_is_hurt() {
    let bamboo = MobStack {
        item: "minecraft:bamboo".into(),
        count: 1,
    };
    let meal = actions(3, |t| MobSenses {
        held: Some(&bamboo),
        hurt: t == 2,
        ..alone()
    });

    assert_eq!(meal[2].looks, on(&["sitting", "eating"], false));
    assert!(meal[2].throw_item.is_some());
}

#[test]
fn a_playful_one_rolls_and_a_lazy_one_lies_on_its_back() {
    for (gene, key) in [("playful", "rolling"), ("lazy", "on_back")] {
        let day = actions(3_000, |_| MobSenses {
            variant: Some(gene),
            ..alone()
        });
        assert!(day.iter().any(|a| a.looks == on(&[key], true)), "{gene}");
    }
}

#[test]
fn a_weak_baby_sneezes_and_has_half_the_health() {
    let day = actions(5_000, |_| MobSenses {
        variant: Some("weak"),
        baby: true,
        ..alone()
    });

    assert!(day.iter().any(|a| a.looks == on(&["sneezing"], true)));
    assert!(day.iter().any(|a| a.looks == on(&["sneezing"], false)));
    let grown = day[0].attributes.expect("attributes");
    assert!((grown.health - 10.0).abs() < f32::EPSILON);
}
