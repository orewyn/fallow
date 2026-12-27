//! A gateway of the End that leads nowhere: the plugin finds its exit and builds the gateway
//! back, and what entered comes out beside it.

use orewyn::test::prelude::*;

#[test]
fn a_gateway_with_no_exit_gets_an_island_and_a_way_back() {
    Scenario::new()
        .plugin_under_test()
        .dimension("orewyn:world", "minecraft:the_end")
        .physics()
        .player("alice")
        // East of the middle of an empty End, so the island is made 1280 blocks out.
        .console(1, "setblock 20 64 0 minecraft:end_gateway")
        .console(5, "tp alice 20.5 64 0.5")
        .observe_block(30, "alice", 1274, 85, -3)
        .observe_block(30, "alice", 1274, 86, -3)
        .observe_block(30, "alice", 1274, 75, -2)
        // Back through the new gateway, and then into the first one again.
        .console(35, "tp alice 1274.5 85 -2.5")
        .console(55, "tp alice 20.5 64 0.5")
        .steps(70)
        .assert(|view| {
            let blocks = view.blocks("alice");
            let holds = |at: usize, name: &str| blocks[at].contains(name);
            assert!(holds(0, "minecraft:end_stone"), "{blocks:?}");
            assert!(holds(1, "minecraft:end_gateway"), "{blocks:?}");
            assert!(holds(2, "minecraft:bedrock"), "{blocks:?}");
            let log = format!("{:?}", view.log());
            let came_to = |at: &str| log.matches(at).count();
            // Beside the way back, both times; the second visit asks for no search.
            assert_eq!(came_to("\"1274.5,76.0,-1.5 looking"), 2, "{log}");
            // Beside the first gateway, on its way back.
            assert_eq!(came_to("\"20.5,67.0,0.5 looking"), 1, "{log}");
        });
}
