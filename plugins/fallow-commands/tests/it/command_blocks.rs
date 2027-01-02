//! What command blocks do, as a player sees it.

use orewyn::test::prelude::*;

use crate::commands::{alice, said};

/// Alice's arena, where the console runs `lines`, one every five steps from step 5 on.
fn built(lines: &[&str]) -> Scenario {
    let mut scenario = alice();
    for (i, line) in (0..).zip(lines) {
        scenario = scenario.console(5 + i * 5, line);
    }
    scenario
}

/// The last block that alice saw at each observation.
fn last_block(view: &View) -> String {
    format!("{:?}", view.blocks("alice").last())
}

#[test]
fn a_signal_runs_an_impulse_block_once() {
    built(&[
        "setblock 2 64 2 command_block",
        "data merge block 2 64 2 {Command:\"say boom\"}",
        "setblock 2 64 3 redstone_block",
    ])
    .steps(30)
    .assert(|view| {
        assert_eq!(said(view, "alice").matches("boom").count(), 1);
    });
}

#[test]
fn a_powered_repeating_block_runs_in_every_tick() {
    built(&[
        "setblock 2 64 2 repeating_command_block",
        "data merge block 2 64 2 {Command:\"say again\"}",
        "setblock 2 64 3 redstone_block",
        "setblock 2 64 3 air",
    ])
    .steps(25)
    .assert(|view| {
        let heard = said(view, "alice").matches("again").count();
        // Five steps of three ticks, and it ran in each tick while it had its signal.
        assert!((13..=17).contains(&heard), "{heard}");
    });
}

#[test]
fn a_chain_runs_in_order_in_one_tick_and_follows_its_conditions() {
    built(&[
        "setblock 3 64 2 chain_command_block[conditional=false,facing=east]",
        "data merge block 3 64 2 {auto:1b,Command:\"setblock 2 66 2 stone\"}",
        "setblock 4 64 2 chain_command_block[conditional=true,facing=east]",
        "data merge block 4 64 2 {auto:1b,Command:\"setblock 2 66 2 gold_block\"}",
        "setblock 5 64 2 chain_command_block[conditional=false,facing=east]",
        "data merge block 5 64 2 {auto:1b,Command:\"nothing_of_the_kind\"}",
        "setblock 6 64 2 chain_command_block[conditional=true,facing=east]",
        "data merge block 6 64 2 {auto:1b,Command:\"setblock 2 66 2 dirt\"}",
        "setblock 2 64 2 command_block[conditional=false,facing=east]",
        "data merge block 2 64 2 {Command:\"say head\"}",
        "setblock 1 64 2 redstone_block",
    ])
    .observe_block(75, "alice", 2, 66, 2)
    .steps(80)
    .assert(|view| {
        assert!(
            last_block(view).contains("gold_block"),
            "{}",
            last_block(view)
        );
    });
}

#[test]
fn a_command_block_keeps_its_last_output_and_success_count() {
    built(&[
        "setblock 2 64 2 command_block",
        "data merge block 2 64 2 {Command:\"difficulty\"}",
        "setblock 2 64 3 redstone_block",
    ])
    .at(30, "alice", Action::Command("data get block 2 64 2".into()))
    .steps(40)
    .assert(|view| {
        let data = said(view, "alice");
        assert!(data.contains("SuccessCount: [gold]1"), "{data}");
        assert!(data.contains("difficulty is"), "{data}");
    });
}

#[test]
fn command_blocks_do_nothing_while_their_rule_is_off() {
    built(&[
        "gamerule command_blocks_work false",
        "setblock 2 64 2 command_block",
        "data merge block 2 64 2 {Command:\"say boom\"}",
        "setblock 2 64 3 redstone_block",
    ])
    .steps(30)
    .assert(|view| {
        assert!(!said(view, "alice").contains("boom"));
    });
}

#[test]
fn a_chain_is_cut_at_the_longest_sequence() {
    // Blocks that are not active run nothing, and count towards the length.
    for (longest, reached) in [(2, false), (3, true)] {
        let rule = format!("gamerule max_command_sequence_length {longest}");
        built(&[
            "setblock 3 64 2 chain_command_block[conditional=false,facing=east]",
            "setblock 4 64 2 chain_command_block[conditional=false,facing=east]",
            "setblock 5 64 2 chain_command_block[conditional=false,facing=east]",
            "data merge block 5 64 2 {auto:1b,Command:\"say far\"}",
            "setblock 2 64 2 command_block[conditional=false,facing=east]",
            "data merge block 2 64 2 {Command:\"say head\"}",
            &rule,
            "setblock 1 64 2 redstone_block",
        ])
        .steps(60)
        .assert(move |view| {
            let heard = said(view, "alice");
            assert!(heard.contains("head"), "{heard}");
            assert_eq!(
                heard.contains("[Server] far"),
                reached,
                "{longest}: {heard}"
            );
        });
    }
}

#[test]
fn a_chain_block_that_a_player_places_is_always_active() {
    built(&["gamemode creative alice", "give alice chain_command_block"])
        .at(20, "alice", Action::Use(2, 63, 2, Face::Up))
        .at(30, "alice", Action::Command("data get block 2 64 2".into()))
        .steps(40)
        .assert(|view| {
            let data = said(view, "alice");
            assert!(data.contains("auto: [gold]1"), "{data}");
        });
}
