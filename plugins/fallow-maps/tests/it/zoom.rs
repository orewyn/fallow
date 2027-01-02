//! Paper around a filled map, and a filled map used on a banner.

use orewyn::test::Face;
use orewyn::test::{Action, Scenario};

/// Ann uses an empty map, which gives her the map 0, before the step.
fn with_map() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .console(1, "give Ann minecraft:map")
        .at(3, "Ann", Action::UseItem(0.0, 0.0))
}

#[test]
fn a_map_in_eight_paper_becomes_a_wider_map() {
    let items: Vec<String> = (0..9)
        .map(|slot| {
            let item = if slot == 4 {
                "filled_map\",components:{\"minecraft:map_id\":0}"
            } else {
                "paper\""
            };
            format!("{{Slot:{slot}b,count:1,id:\"minecraft:{item}}}")
        })
        .collect();
    with_map()
        // A crafter faces north, and throws what it makes at Ann.
        .console(
            6,
            &format!("setblock 0 64 2 crafter{{Items:[{}]}}", items.join(",")),
        )
        .console(8, "setblock 0 64 3 redstone_block")
        .steps(60)
        .assert(|view| {
            let maps = format!("{:?}", view.log().of_kind("map-data"));
            assert!(view.map_colors("Ann", 1).len() == 16_384, "{maps}");
        });
}
