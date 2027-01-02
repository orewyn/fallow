//! What a player sees of a villager that `fallow:mobs/villager` trades for.

use orewyn::test::prelude::*;

/// The arena with a villager of `data` by the player, who has 4 wheat.
fn beside(data: &str) -> Scenario {
    let summon = format!("summon minecraft:villager 1.5 64 0.5 {{NoAI:1b,{data}}}");
    Scenario::new()
        .plugin_under_test()
        .without("vanilla:trading")
        .arena()
        .player("alice")
        .watch_entities("alice")
        .console(1, "gamemode survival alice")
        .console(1, "give alice minecraft:wheat 4")
        .console(2, &summon)
        .at(10, "alice", Action::UseEntity("villager".into()))
}

const FARMER: &str =
    "VillagerData:{profession:\"minecraft:farmer\",level:1,type:\"minecraft:plains\"}";

/// Puts the wheat of the first hotbar slot into the first payment slot and takes the
/// result, from step `at` on.
fn pay(scenario: Scenario, at: u64) -> Scenario {
    scenario
        .at(at, "alice", Action::ClickMenu(30))
        .at(at + 1, "alice", Action::ClickMenu(0))
        .at(at + 2, "alice", Action::ClickMenu(2))
}

#[test]
fn a_villager_draws_offers_at_its_first_use() {
    beside(FARMER).steps(30).assert(|view| {
        let screens = view.log().of_kind("screen");
        assert!(!screens.is_empty(), "{:?}", view.log());
    });
}

#[test]
fn a_trade_levels_the_villager_up_and_is_remembered() {
    // One use left, and one experience point short of level 2.
    let offers = "Xp:9,Offers:{Recipes:[{buy:{id:\"minecraft:wheat\",count:4},\
                  sell:{id:\"minecraft:emerald\",count:1},maxUses:1,xp:2}]}";
    let first = pay(beside(&format!("{FARMER},{offers}")), 16)
        .at(20, "alice", Action::CloseMenu)
        .console(22, "clear alice")
        .console(23, "give alice minecraft:wheat 4")
        .at(26, "alice", Action::UseEntity("villager".into()));
    pay(first, 32).steps(40).assert(|view| {
        let traded = view.log().of_kind("sound");
        let traded = traded
            .iter()
            .filter(|o| o.value.starts_with("minecraft:entity.villager.yes"));
        assert_eq!(traded.count(), 1, "{:?}", view.log());
        // The wheat reached the payment slot again, so only the used up offer stopped it.
        let inventory = view.log().of_kind("inventory");
        let paid = inventory
            .iter()
            .any(|o| o.step >= 32 && o.value.contains("[(0, Stack"));
        assert!(paid, "{:?}", view.log());
        // A trade gives 3 to 6 experience, and 5 more when the villager levels up.
        let experience = view.log().of_kind("experience");
        let total = experience.last().and_then(|o| o.value.split(' ').nth(1));
        let total = total.and_then(|n| n.parse::<u32>().ok());
        assert!(total >= Some(8), "{:?}", view.log());
    });
}

#[test]
fn a_nitwit_opens_no_screen() {
    beside("VillagerData:{profession:\"minecraft:nitwit\",level:1,type:\"minecraft:plains\"}")
        .steps(30)
        .assert(|view| {
            let screens = view.log().of_kind("screen");
            assert!(screens.is_empty(), "{screens:?}");
        });
}

/// Uses the last item of the held stack on a farmer: the item is used up and no screen opens.
fn takes_without_a_screen(item: &str) {
    beside(FARMER)
        .console(3, "clear alice")
        .console(4, &format!("give alice {item}"))
        .steps(30)
        .assert(|view| {
            let inventory = view.log().of_kind("inventory");
            let used = inventory.last().is_some_and(|o| o.value.ends_with(" []"));
            assert!(used, "{inventory:?}");
            let screens = view.log().of_kind("screen");
            assert!(screens.is_empty(), "{screens:?}");
        });
}

#[test]
fn the_last_name_tag_opens_no_screen() {
    takes_without_a_screen("minecraft:name_tag[custom_name='\"Bob\"']");
}

#[test]
fn the_last_villager_spawn_egg_opens_no_screen() {
    takes_without_a_screen("minecraft:villager_spawn_egg");
}

/// A farmer that sells one emerald for 4 wheat.
const EMERALD: &str = "Offers:{Recipes:[{buy:{id:\"minecraft:wheat\",count:4},\
                       sell:{id:\"minecraft:emerald\",count:1}}]}";

/// An advancement of a data pack for a trade that gives `item`.
fn bought(item: &str) -> String {
    format!(
        "{{\"display\":{{\"icon\":{{\"id\":\"{item}\"}},\"title\":\"bought_{item}\",\
         \"description\":\"\"}},\"criteria\":{{\"bought\":{{\"trigger\":\
         \"minecraft:villager_trade\",\"conditions\":{{\"item\":{{\"items\":\"{item}\"}}}}}}}}}}"
    )
}

#[test]
fn a_trade_gets_the_advancement_of_a_data_pack_for_the_traded_item() {
    let trade = beside(&format!("{FARMER},{EMERALD}"))
        .data_pack(
            "data/test/advancement/emerald.json",
            bought("minecraft:emerald"),
        )
        .data_pack(
            "data/test/advancement/bread.json",
            bought("minecraft:bread"),
        );
    pay(trade, 16).steps(40).assert(|view| {
        let said = view.messages("alice");
        let told = |title: &str| said.iter().any(|line| line.contains(title));
        assert!(told("bought_minecraft:emerald"), "{said:?}");
        assert!(!told("bought_minecraft:bread"), "{said:?}");
    });
}

#[test]
fn a_trade_at_world_height_gets_vanillas_two_advancements() {
    let trade = beside(&format!("{FARMER},{EMERALD},NoGravity:1b"))
        // Orewyn has no advancements of its own.
        .sibling("fallow-advancements")
        .console(3, "tp alice 0.5 320 0.5")
        .console(4, "tp @e[type=minecraft:villager] 1.5 320 0.5")
        .at(12, "alice", Action::UseEntity("villager".into()));
    pay(trade, 18).steps(80).assert(|view| {
        let said = view.messages("alice");
        for name in ["adventure.trade.title", "adventure.trade_at_world_height"] {
            assert!(said.iter().any(|line| line.contains(name)), "{said:?}");
        }
    });
}

#[test]
fn a_villager_offers_the_trades_of_a_data_pack() {
    // No vanilla farmer takes 4 wheat, so only the offer of the pack can be paid.
    let pack = beside(FARMER)
        .data_pack(
            "data/minecraft/trade_set/farmer/level_1.json",
            r#"{"amount":1,"trades":"acme:gem"}"#,
        )
        .data_pack(
            "data/acme/villager_trade/gem.json",
            r#"{"wants":{"id":"minecraft:wheat","count":4},"gives":{"id":"minecraft:diamond"}}"#,
        );
    pay(pack, 16).steps(30).assert(|view| {
        let sounds = view.log().of_kind("sound");
        let traded = sounds
            .iter()
            .any(|o| o.value.starts_with("minecraft:entity.villager.yes"));
        assert!(traded, "{:?}", view.log());
    });
}
