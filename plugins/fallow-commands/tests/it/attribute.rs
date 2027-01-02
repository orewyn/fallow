//! What a player and the console see of `/attribute`.

use crate::commands::{assert_said, said, two_players, typed};

#[test]
fn attribute_reads_and_changes_players_with_vanillas_words() {
    let lines = [
        "attribute bob minecraft:max_health get",
        "attribute bob max_health base set 30",
        "attribute bob max_health modifier add acme:boots 0.5 add_multiplied_total",
        "attribute bob max_health modifier add acme:boots 1 add_value",
        "attribute bob max_health get",
        "attribute bob max_health modifier value get acme:boots 10",
        "attribute bob max_health modifier remove acme:boots",
        "attribute bob max_health modifier remove acme:boots",
        "attribute bob max_health base get",
        "attribute bob max_health base reset",
        "attribute bob attack_damage get",
    ];
    typed(two_players().keep_players(), 20, &lines)
        .steps(240)
        .assert(|view| {
            assert_said(
                &said(view, "alice"),
                &[
                    "Value of attribute Max Health for entity bob is 20.0",
                    "Base value for attribute Max Health for entity bob set to 30.0",
                    "Added modifier acme:boots to attribute Max Health for entity bob",
                    "Modifier acme:boots is already present on attribute Max Health for entity bob",
                    "Value of attribute Max Health for entity bob is 45.0",
                    "Value of modifier acme:boots on attribute Max Health for entity bob is 0.5",
                    "Removed modifier acme:boots from attribute Max Health for entity bob",
                    "Attribute Max Health for entity bob has no modifier acme:boots",
                    "Base value of attribute Max Health for entity bob is 30.0",
                    "Base value for attribute Max Health for entity bob reset to default 20.0",
                    "Entity bob has no attribute minecraft:attack_damage",
                ],
            );
        });
}

#[test]
fn attribute_changes_what_a_mob_heeds() {
    let lines = [
        "summon cow 4 64 4",
        "attribute @e[type=cow,limit=1] max_health base set 40",
        "attribute @e[type=cow,limit=1] max_health base get",
        "attribute @e[type=cow,limit=1] movement_speed base set 1",
    ];
    // The mob plugin says what a cow starts with; Orewyn has no mobs of its own.
    let scenario = two_players().sibling("fallow-mobs").mobs("fallow:mobs");
    typed(scenario, 20, &lines).steps(100).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Base value for attribute Max Health for entity minecraft:cow set to 40.0",
                "Base value of attribute Max Health for entity minecraft:cow is 40.0",
                "Entity minecraft:cow has no attribute Speed",
            ],
        );
    });
}
