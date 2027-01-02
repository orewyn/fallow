//! Command blocks with the circuits of `fallow:redstone` beside them.

use orewyn::test::prelude::*;

#[test]
fn a_comparator_reads_the_success_count_of_a_command_block() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(5, "setblock 2 64 2 command_block")
        .console(10, "data merge block 2 64 2 {Command:\"say ran\"}")
        .console(
            15,
            "setblock 3 64 2 comparator[facing=west,mode=compare,powered=false]",
        )
        .console(20, "setblock 2 64 3 redstone_block")
        .observe_block(35, "alice", 3, 64, 2)
        .steps(40)
        .assert(|view| {
            let seen = format!("{:?}", view.blocks("alice").last());
            assert!(seen.contains("powered=true"), "{seen}");
        });
}
