//! A bat of `fallow:mobs` flies as fast as vanilla's and is heard taking off.

use orewyn::test::prelude::*;

use crate::instance::watched;

/// Vanilla's bat flies about 0.33 blocks a tick along each axis that it steers on, and clients
/// are told where it is every third tick. A drive alone reaches about two thirds of that.
const FAST: f64 = 0.85;

#[test]
fn a_bat_that_a_player_wakes_is_heard_taking_off_and_flies_as_fast_as_vanillas() {
    watched()
        .console(1, "setblock 10 66 0 minecraft:stone")
        .console(3, "summon minecraft:bat 10.5 65 0.5")
        .console(60, "tp alice 9.5 64 0.5")
        .steps(260)
        .assert(|view| {
            let heard = view.log().of_kind("level-event");
            assert!(
                heard.iter().any(|o| o.value.starts_with("1025 ")),
                "{heard:?}"
            );
            let seen = view.entities("alice");
            let east: Vec<f64> = seen.iter().map(|s| s.at[0]).collect();
            let longest = east
                .windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0, f64::max);
            assert!(longest > FAST, "{longest}: {seen:?}");
        });
}
