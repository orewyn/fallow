use alloc::vec;

use super::*;

fn bee(ticks: i32, nectar: i8) -> Tag {
    let data = Tag::Compound([("HasNectar".into(), Tag::Byte(nectar))].into());
    Tag::Compound(
        [
            ("entity_data".into(), data),
            (TICKS.into(), Tag::Int(ticks)),
            (MIN_TICKS.into(), Tag::Int(600)),
        ]
        .into(),
    )
}

#[test]
fn the_time_inside_grows_until_a_bee_is_due() {
    let list = Tag::List(vec![bee(590, 1), bee(0, 0)]);
    let mut entity = Compound::from([(BEES.into(), list)]);
    advance(&mut entity, 20);
    let inside = bees(&entity);
    let seen: Vec<_> = inside.iter().map(|b| (b.ticks, b.nectar)).collect();
    assert_eq!(seen, [(610, true), (20, false)]);
    assert!(inside[0].is_due() && !inside[1].is_due());
}

#[test]
fn a_hive_is_read_from_its_state_and_takes_honey() {
    let state = "minecraft:bee_nest[facing=west,honey_level=3]";
    let hive = Hive::parse(state);
    let told = hive.map(|h| (h.facing, h.honey, h.with_honey(5)));
    let full = "minecraft:bee_nest[facing=west,honey_level=5]";
    assert_eq!(told, Some(("west", 3, full.into())));
    assert_eq!(Hive::parse("minecraft:chest[facing=west]"), None);
    assert_eq!(door([1, 2, 3].into(), "west"), [0, 2, 3].into());
}

#[test]
fn honey_and_the_night() {
    assert_eq!(
        [honey_after(0, 1), honey_after(3, 100), honey_after(4, 100)],
        [1, 5, 5]
    );
    assert_eq!(honey_after(FULL, 100), FULL);
    assert!(!stays_in(6_000, false) && stays_in(6_000, true));
    assert!(stays_in(13_000, false) && stays_in(24_000 + 13_000, false));
}
