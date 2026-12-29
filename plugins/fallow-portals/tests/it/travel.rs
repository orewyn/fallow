//! What a player sees of travel: a portal builds its partner, the way back finds the portal
//! that was left, and an end portal leads to the platform of the End.

use orewyn::test::prelude::*;

/// Alice in two or three worlds that `example:twin-worlds` links, with no travel by Orewyn.
fn scenario(other: &str, dimension: &str) -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .sibling("fallow-example-twin-worlds")
        .without("vanilla:portals")
        .worlds(["orewyn:world", other])
        .dimension(other, dimension)
        .arena()
        .player("alice")
        .console(1, "gamemode creative alice")
}

#[test]
fn a_nether_portal_builds_its_partner_and_leads_back_to_it() {
    scenario("orewyn:nether", "minecraft:the_nether")
        .console(2, "fill 1 63 2 4 67 2 minecraft:obsidian")
        .console(3, "fill 2 64 2 3 66 2 minecraft:air")
        .console(10, "setblock 2 64 2 minecraft:fire")
        .console(20, "tp alice 2.5 64 2.5")
        // The Nether is solid to its roof, so the portal stands on a ledge at y 70.
        .observe_block(80, "alice", -1, 70, 0)
        .observe_block(80, "alice", -1, 69, 0)
        // Out of the portal and back in, which leads to the one that was left.
        .at(85, "alice", Action::MoveTo(0.0, 70.0, 1.5))
        .at(100, "alice", Action::MoveTo(0.0, 70.0, 0.5))
        .observe_block(160, "alice", 2, 64, 2)
        // Where a second portal would be, at the scaled place of the way back.
        .observe_block(160, "alice", -1, 70, 0)
        .steps(162)
        .assert(|view| {
            let seen = view.blocks("alice");
            let holds =
                |at: &str, name: &str| seen.iter().any(|s| s.starts_with(at) && s.contains(name));
            assert!(holds("-1,70,0 ", "nether_portal"), "{seen:?}");
            assert!(holds("-1,69,0 ", "obsidian"), "{seen:?}");
            // Back in the frame that was left, with no second portal at the scaled place.
            assert!(holds("2,64,2 ", "nether_portal"), "{seen:?}");
            assert!(holds("-1,70,0 ", "air"), "{seen:?}");
        });
}

#[test]
fn an_end_portal_leads_to_the_platform() {
    scenario("orewyn:end", "minecraft:the_end")
        .console(2, "setblock 2 63 2 minecraft:end_portal")
        .console(5, "tp alice 2.5 63 2.5")
        .observe_block(60, "alice", 100, 48, 0)
        .observe_block(60, "alice", 100, 49, 0)
        .steps(62)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen[0].contains("100,48,0 minecraft:obsidian"), "{seen:?}");
            assert!(seen[1].contains("100,49,0 minecraft:air"), "{seen:?}");
        });
}
