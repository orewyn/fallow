//! What a player sees of `fire_spread_radius_around_player`: whether fire burns the wool beside
//! it, by the radius and by how near a player is who counts.

use crate::instance::wool_burns;

#[test]
fn a_radius_of_minus_one_burns_with_nobody_to_count() {
    assert!(wool_burns(&[
        "gamerule fire_spread_radius_around_player -1",
        "gamemode spectator alice"
    ]));
}

#[test]
fn a_radius_burns_near_a_player() {
    assert!(wool_burns(&[
        "gamerule fire_spread_radius_around_player 64"
    ]));
}

#[test]
fn a_radius_stops_fire_farther_than_it_from_every_player() {
    assert!(!wool_burns(&[
        "gamerule fire_spread_radius_around_player 1"
    ]));
}

#[test]
fn a_spectator_does_not_count() {
    assert!(!wool_burns(&["gamemode spectator alice"]));
}
