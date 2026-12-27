//! What a player sees of `/random`.

use orewyn::test::prelude::*;

use crate::commands::said;

fn script(lines: &[(u64, &str)]) -> Scenario {
    let scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4)
        .player("bob");
    lines.iter().fold(scenario, |scenario, (step, line)| {
        scenario.at(*step, "alice", Action::Command((*line).into()))
    })
}

/// How often `message` was said, in the order of `said`.
fn assert_said_in_order(said: &str, messages: &[&str]) {
    let mut rest = said;
    for message in messages {
        let at = rest.find(message);
        assert!(at.is_some(), "{message}: {said}");
        rest = &rest[at.unwrap_or(0) + message.len()..];
    }
}

#[test]
fn a_sequence_draws_the_numbers_of_vanilla_and_keeps_its_place() {
    // The numbers of `minecraft:dice` with the world seed 0, and then with the salt 7.
    script(&[
        (10, "random value 1..100 dice"),
        // Twice in one tick, before the stored value shows.
        (10, "random value 1..100 minecraft:dice"),
        (30, "random value 1..100 dice"),
        (35, "random roll 1..100 dice"),
        (40, "random reset dice"),
        (45, "random value 1..100 dice"),
        (50, "random reset * 7"),
        (55, "random value 1..100 dice"),
        (60, "random reset *"),
        (65, "random value 1..100 dice"),
    ])
    .reload_at(20)
    .steps(75)
    .assert(|view| {
        assert_said_in_order(
            &said(view, "alice"),
            &[
                "Randomized value: 11",
                "Randomized value: 98",
                "Randomized value: 87",
                "alice rolled 74 (from 1 to 100)",
                "Reset random sequence minecraft:dice",
                "Randomized value: 11",
                "Reset 1 random sequence(s)",
                "Randomized value: 86",
                "Reset 1 random sequence(s)",
                // The salt of the last `reset * 7` stays.
                "Randomized value: 86",
            ],
        );
        let heard = said(view, "bob");
        assert!(heard.contains("alice rolled 74 (from 1 to 100)"), "{heard}");
    });
}

#[test]
fn anyone_draws_a_number_but_only_operators_name_a_sequence() {
    script(&[
        (10, "random value 5..5"),
        (15, "random value 0..2147483647"),
        (20, "random reset dice seed"),
        // A salt and no name of the sequence, and then a salt and no seed of the world.
        (32, "random reset dice 3 true false"),
        (33, "random value 1..100 dice"),
        (34, "random reset dice -5 false"),
        (36, "random value 1..100 dice"),
    ])
    .at(25, "bob", Action::Command("random value 3..4".into()))
    .at(30, "bob", Action::Command("random value 3..4 dice".into()))
    .steps(40)
    .assert(|view| {
        assert_said_in_order(
            &said(view, "alice"),
            &[
                "The range of the random value must be at least 1",
                "The range of the random value must be at most 2147483647",
                "Invalid integer 'seed'",
                "Randomized value: 93",
                "Randomized value: 86",
            ],
        );
        let bob = said(view, "bob");
        assert_eq!(bob.matches("Randomized value: ").count(), 1, "{bob}");
    });
}
