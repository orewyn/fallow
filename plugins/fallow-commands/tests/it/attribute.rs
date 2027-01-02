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
        "attribute bob minecraft:scale base set 2",
        "attribute bob scale get",
        "attribute bob scale base reset",
    ];
    typed(two_players().keep_players(), 20, &lines)
        .steps(300)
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
                    "Value of attribute Attack Damage for entity bob is 1.0",
                    "Base value for attribute Scale for entity bob set to 2.0",
                    "Value of attribute Scale for entity bob is 2.0",
                    "Base value for attribute Scale for entity bob reset to default 1.0",
                ],
            );
        });
}

#[test]
fn attribute_changes_any_attribute_of_a_mob() {
    let lines = [
        "summon cow 4 64 4",
        "attribute @e[type=cow,limit=1] max_health base set 40",
        "attribute @e[type=cow,limit=1] max_health base get",
        "attribute @e[type=cow,limit=1] attack_damage base set 7",
        "attribute @e[type=cow,limit=1] attack_damage modifier add acme:claws 3 add_value",
        "attribute @e[type=cow,limit=1] attack_damage get",
        "attribute @e[type=cow,limit=1] attack_damage modifier value get acme:claws",
        "attribute @e[type=cow,limit=1] attack_damage modifier remove acme:claws",
        "attribute @e[type=cow,limit=1] attack_damage base get",
        "attribute @e[type=cow,limit=1] attack_damage base reset",
        "attribute @e[type=cow,limit=1] attack_damage base get",
    ];
    // Only a plugin that runs the mobs gives a cow its health.
    let players = two_players().sibling("fallow-mobs").mobs("fallow:mobs");
    typed(players, 20, &lines).steps(240).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Base value for attribute Max Health for entity minecraft:cow set to 40.0",
                "Base value of attribute Max Health for entity minecraft:cow is 40.0",
                "Base value for attribute Attack Damage for entity minecraft:cow set to 7.0",
                "Added modifier acme:claws to attribute Attack Damage for entity minecraft:cow",
                "Value of attribute Attack Damage for entity minecraft:cow is 10.0",
                "Value of modifier acme:claws on attribute Attack Damage for entity minecraft:cow is 3.0",
                "Removed modifier acme:claws from attribute Attack Damage for entity minecraft:cow",
                "Base value of attribute Attack Damage for entity minecraft:cow is 7.0",
                "Base value for attribute Attack Damage for entity minecraft:cow reset",
                "Base value of attribute Attack Damage for entity minecraft:cow is 2.0",
            ],
        );
    });
}

/// Every entry of vanilla's `attribute` registry.
const EVERY: &str = "air_drag_modifier armor armor_toughness attack_damage attack_knockback \
    attack_speed below_name_distance block_break_speed block_interaction_range bounciness \
    burning_time camera_distance explosion_knockback_resistance entity_interaction_range \
    fall_damage_multiplier flying_speed follow_range friction_modifier gravity jump_strength \
    knockback_resistance luck max_absorption max_health mining_efficiency movement_efficiency \
    movement_speed name_tag_distance oxygen_bonus safe_fall_distance scale sneaking_speed \
    spawn_reinforcements step_height submerged_mining_speed sweeping_damage_ratio tempt_range \
    water_movement_efficiency waypoint_receive_range waypoint_transmit_range";

#[test]
fn every_attribute_takes_a_base_on_a_player_and_a_mob() {
    let mut lines = Vec::from([String::from("summon cow 4 64 4")]);
    for name in EVERY.split_whitespace() {
        for target in ["bob", "@e[type=cow,limit=1]"] {
            lines.push(format!("attribute {target} {name} base set 1"));
        }
    }
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let players = two_players().sibling("fallow-mobs").mobs("fallow:mobs");
    typed(players, 2, &lines).steps(200).assert(|view| {
        let said = said(view, "alice");
        let set = said.matches("set to 1.0").count();
        assert_eq!(set, 2 * EVERY.split_whitespace().count(), "{said}");
    });
}
