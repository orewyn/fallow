//! What a player sees of beds and respawn anchors.

use orewyn::test::prelude::*;

use crate::common::{rested, said, times};

/// Whether alice heard the line of this translation key.
fn heard(view: &View, key: &str) -> bool {
    said(view).iter().any(|m| m.contains(key))
}

fn click_bed(scenario: Scenario, step: u64) -> Scenario {
    scenario.at(step, "alice", Action::Use(2, 64, 0, Face::Up))
}

/// A bed whose head lies east of its foot, beside alice.
fn bedroom() -> Scenario {
    rested("sleep")
        .console(
            1,
            "setblock 2 64 0 minecraft:red_bed[facing=east,part=foot]",
        )
        .console(
            1,
            "setblock 3 64 0 minecraft:red_bed[facing=east,part=head]",
        )
}

#[test]
fn a_sleeper_skips_the_night() {
    click_bed(bedroom().console(2, "time set night"), 5)
        .at(60, "alice", Action::Command("time query daytime".into()))
        .steps(64)
        .assert(|view| {
            assert!(heard(view, "block.minecraft.set_spawn"), "{:?}", said(view));
            assert!(heard(view, "sleep.skipping_night"), "{:?}", said(view));
            let t = times(view);
            assert!(t[0] < 200, "morning: {t:?}");
        });
}

#[test]
fn half_of_the_players_are_not_all_of_them() {
    click_bed(bedroom().player("bob").console(2, "time set night"), 5)
        .at(60, "alice", Action::Command("time query daytime".into()))
        .steps(64)
        .assert(|view| {
            assert!(heard(view, "sleep.players_sleeping"), "{:?}", said(view));
            let t = times(view);
            assert!(t[0] >= 13_000, "still night: {t:?}");
        });
}

#[test]
fn nobody_sleeps_by_day() {
    click_bed(bedroom(), 5).steps(12).assert(|view| {
        assert!(
            heard(view, "block.minecraft.bed.no_sleep"),
            "{:?}",
            said(view)
        );
    });
}

#[test]
fn a_charged_anchor_outside_the_nether_explodes() {
    rested("sleep")
        .console(1, "setblock 2 64 0 minecraft:respawn_anchor[charges=1]")
        .at(5, "alice", Action::Use(2, 64, 0, Face::Up))
        .observe_block(12, "alice", 2, 64, 0)
        .steps(16)
        .assert(|view| {
            let blocks = view.blocks("alice");
            assert!(
                blocks.iter().any(|b| !b.contains("respawn_anchor")),
                "{blocks:?}"
            );
        });
}

#[test]
fn a_monster_near_the_bed_keeps_a_player_awake() {
    let night = bedroom()
        .console(2, "time set night")
        .console(3, "summon zombie 8 64 0 {NoAI:1b}");
    click_bed(night, 8)
        .at(60, "alice", Action::Command("time query daytime".into()))
        .steps(64)
        .assert(|view| {
            assert!(
                heard(view, "block.minecraft.bed.not_safe"),
                "{:?}",
                said(view)
            );
            let t = times(view);
            assert!(t[0] >= 13_000, "still night: {t:?}");
        });
}

#[test]
fn a_monster_far_above_the_bed_does_not() {
    let night = bedroom()
        .console(2, "time set night")
        .console(3, "summon zombie 3 72 0 {NoAI:1b,NoGravity:1b}");
    click_bed(night, 8).steps(16).assert(|view| {
        assert!(
            !heard(view, "block.minecraft.bed.not_safe"),
            "{:?}",
            said(view)
        );
    });
}
