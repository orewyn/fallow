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

/// Says `word` when the data of the villager holds `nbt`.
fn when(nbt: &str, word: &str) -> String {
    format!(
        "execute if data entity @e[type=minecraft:villager,limit=1] {nbt} run tellraw alice \"{word}\""
    )
}

const FARMER: &str =
    "VillagerData:{profession:\"minecraft:farmer\",level:1,type:\"minecraft:plains\"}";

#[test]
fn a_villager_draws_offers_and_keeps_them() {
    beside(FARMER)
        // Each step into the saved data, so that a failure says how far it got.
        .console(20, &when("VillagerData", "job"))
        .console(20, &when("Offers", "offers"))
        .console(20, &when("Offers.Recipes[0]", "one"))
        .console(20, &when("Offers.Recipes[1]", "drawn"))
        .steps(30)
        .assert(|view| {
            let screens = view.log().of_kind("screen");
            assert!(!screens.is_empty(), "{:?}", view.log());
            let said = view.messages("alice");
            for word in ["job", "offers", "one", "drawn"] {
                let heard = said.iter().any(|line| line.contains(word));
                assert!(heard, "no {word}: {:?}", view.log());
            }
        });
}

#[test]
fn a_trade_moves_the_items_and_levels_the_villager_up() {
    let offers = "Xp:9,Offers:{Recipes:[{buy:{id:\"minecraft:wheat\",count:4},\
                  sell:{id:\"minecraft:emerald\",count:1},maxUses:16,xp:2}]}";
    beside(&format!("{FARMER},{offers}"))
        // The wheat from the hotbar into the first payment slot, then the result.
        .at(16, "alice", Action::ClickMenu(30))
        .at(17, "alice", Action::ClickMenu(0))
        .at(18, "alice", Action::ClickMenu(2))
        .console(26, &when("{Xp:11,VillagerData:{level:2}}", "levelled"))
        .console(26, &when("{Offers:{Recipes:[{uses:1}]}}", "used"))
        // The new level brought offers of its own.
        .console(26, &when("Offers.Recipes[1]", "more"))
        .steps(40)
        .assert(|view| {
            let said = view.messages("alice");
            for word in ["levelled", "used", "more"] {
                let heard = said.iter().any(|line| line.contains(word));
                assert!(heard, "no {word}: {:?}", view.log());
            }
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
