//! The plugin in an instance: a player brushes suspicious blocks.

use orewyn::test::{Action, Face, Scenario, View};

/// The block that the player brushes.
const AT: (i32, i32, i32) = (2, 65, 0);

/// Earned by the loot of the desert well.
const DUG: &str = r#"{"display":{"icon":{"id":"minecraft:brush"},"title":"Dug","description":"x"},
    "criteria":{"well":{"trigger":"minecraft:player_generates_container_loot",
    "conditions":{"loot_tables":"minecraft:archaeology/desert_well"}}}}"#;

/// Ann with a brush, who clicks at step 5 on a block of `kind` with the loot of `table`.
fn brushing(kind: &str, table: &str) -> Scenario {
    let (x, y, z) = AT;
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("Ann")
        .watch_entities("Ann")
        .data_pack("data/test/advancement/dug.json", DUG)
        .console(1, "give Ann minecraft:brush")
        .console(2, &format!("setblock {x} {} {z} stone", y - 1))
        .console(
            2,
            &format!("setblock {x} {y} {z} {kind}{{LootTable:\"{table}\"}}"),
        )
        .at(3, "Ann", Action::Look(-90.0, 5.0))
        .at(5, "Ann", Action::Use(x, y, z, Face::West))
}

/// The scenario with the block and its block entity looked at in each of `steps`.
fn looking(mut scenario: Scenario, steps: &[u64]) -> Scenario {
    let (x, y, z) = AT;
    for &step in steps {
        scenario = scenario
            .observe_block(step, "Ann", x, y, z)
            .observe_block_entity(step, "Ann", x, y, z);
    }
    scenario
}

/// What the log holds of `kind`, in order.
fn seen(view: &View, kind: &str) -> Vec<String> {
    let log = view.log();
    log.of_kind(kind).iter().map(|o| o.value.clone()).collect()
}

#[test]
fn brushing_dusts_a_block_in_steps_and_brings_out_one_item() {
    looking(
        brushing("suspicious_sand", "minecraft:archaeology/desert_well"),
        &[10, 16, 24, 45],
    )
    .steps(70)
    .assert(|view| {
        let blocks = seen(view, "block");
        let dusted = |n| format!("2,65,0 minecraft:suspicious_sand[dusted={n}]");
        assert_eq!(
            blocks,
            [
                dusted(1),
                dusted(2),
                dusted(3),
                "2,65,0 minecraft:sand".into()
            ],
        );
        let entities = seen(view, "block-entity");
        assert!(
            entities[0].contains("hit_direction:4,item:"),
            "{entities:?}"
        );
        assert_eq!(seen(view, "level-event").len(), 1);
        assert_eq!(seen(view, "item-entity").len(), 1);
        let inventory = seen(view, "inventory");
        let last = inventory.last().map_or("", String::as_str);
        // The brush has worn by one, and the item is picked up.
        assert!(
            last.contains("damage: 1") && last.contains("(37,"),
            "{last}"
        );
        let earned = seen(view, "advancements");
        assert!(earned.iter().any(|a| a.contains("test:dug")), "{earned:?}");
    });
}

#[test]
fn a_block_that_is_left_alone_settles_back() {
    looking(
        brushing(
            "suspicious_gravel",
            "minecraft:archaeology/trail_ruins_common",
        )
        .at(16, "Ann", Action::ReleaseItem),
        &[16, 70],
    )
    .steps(80)
    .assert(|view| {
        let dusted = |n| format!("2,65,0 minecraft:suspicious_gravel[dusted={n}]");
        assert_eq!(seen(view, "block"), [dusted(2), dusted(0)]);
        let entities = seen(view, "block-entity");
        assert!(entities[0].contains("hit_direction"), "{entities:?}");
        assert!(!entities[1].contains("hit_direction"), "{entities:?}");
        assert!(entities[1].contains("item:"), "{entities:?}");
        assert!(seen(view, "item-entity").is_empty());
    });
}

#[test]
fn a_brushed_block_breaks_when_it_falls() {
    let (x, y, z) = AT;
    looking(
        brushing("suspicious_sand", "minecraft:archaeology/desert_well")
            .at(12, "Ann", Action::ReleaseItem)
            .console(14, &format!("setblock {x} {} {z} air", y - 1)),
        &[30],
    )
    .observe_block(30, "Ann", x, y - 1, z)
    .steps(40)
    .assert(|view| {
        // Neither where it was nor where it fell to.
        let blocks = seen(view, "block");
        assert_eq!(blocks.len(), 2, "{blocks:?}");
        assert!(
            blocks.iter().all(|b| b.ends_with("minecraft:air")),
            "{blocks:?}"
        );
        assert!(seen(view, "item-entity").is_empty());
    });
}
