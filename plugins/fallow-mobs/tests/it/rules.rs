//! The rules of the bodies of the mobs of a world that names `fallow:mobs`, seen with the
//! shears and the brush of a dispenser.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// A dispenser with shears that faces the block in which a `mob` stands, and is powered. A
/// fence keeps the mob there.
fn sheared(mob: &str) -> Scenario {
    dispensed("shears", mob, "{}")
}

/// The same with a `tool`, and a mob summoned with `data`.
fn dispensed(tool: &str, mob: &str, data: &str) -> Scenario {
    watched()
        .console(1, "fill 3 64 -1 5 64 1 minecraft:oak_fence")
        .console(
            2,
            &format!(
                "setblock 3 64 0 minecraft:dispenser[facing=east]\
                 {{Items:[{{Slot:0b,id:\"minecraft:{tool}\",count:1}}]}}"
            ),
        )
        .console(2, "setblock 4 64 0 minecraft:air")
        .console(3, &format!("summon minecraft:{mob} 4.5 64 0.5 {data}"))
        .console(20, "setblock 2 64 0 minecraft:redstone_block")
        .steps(60)
}

fn seen(view: &View, kind: &str) -> bool {
    view.entities("alice").iter().any(|s| s.kind == kind)
}

#[test]
fn a_shorn_sheep_drops_its_wool() {
    sheared("sheep").assert(|view| {
        assert!(seen(view, "item"), "{:?}", view.entities("alice"));
    });
}

#[test]
fn a_mooshroom_turns_into_a_cow_under_the_shears() {
    sheared("mooshroom").assert(|view| {
        assert!(seen(view, "cow"), "{:?}", view.entities("alice"));
    });
}

#[test]
fn a_snow_golem_loses_its_pumpkin() {
    sheared("snow_golem").assert(|view| {
        assert!(seen(view, "item"), "{:?}", view.entities("alice"));
    });
}

#[test]
fn a_brush_takes_a_scute_off_an_armadillo() {
    dispensed("brush", "armadillo", "{}").assert(|view| {
        assert!(seen(view, "item"), "{:?}", view.entities("alice"));
    });
}

#[test]
fn a_copper_golem_loses_its_poppy() {
    let poppy = "{equipment:{saddle:{id:\"minecraft:poppy\",count:1}}}";
    dispensed("shears", "copper_golem", poppy).assert(|view| {
        assert!(seen(view, "item"), "{:?}", view.entities("alice"));
    });
}

#[test]
fn a_sulfur_cube_loses_its_block() {
    let block = "{equipment:{body:{id:\"minecraft:stone\",count:1}}}";
    dispensed("shears", "sulfur_cube", block).assert(|view| {
        assert!(seen(view, "item"), "{:?}", view.entities("alice"));
    });
}
