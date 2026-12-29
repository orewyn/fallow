//! What the types of the mobs say.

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
