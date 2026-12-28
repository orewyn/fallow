//! What a player sees of the weather: its length is the one that was asked for.

use orewyn::test::prelude::*;

use crate::common::rested;

#[test]
fn rain_stops_after_the_time_that_weather_gave_it() {
    rested("run")
        .at(5, "alice", Action::Command("weather rain 2s".into()))
        .steps(120)
        .assert(|view| {
            // Game event 1 starts the rain of a client and 2 stops it.
            let events = view.log().of_kind("weather");
            let rain: Vec<&str> = events
                .iter()
                .filter_map(|o| o.value.split(' ').next())
                .filter(|event| matches!(*event, "1" | "2"))
                .collect();
            assert_eq!(rain, ["1", "2"], "{events:?}");
        });
}
