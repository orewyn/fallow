//! An instance with nobody online leaves the plugins alone.

use std::collections::BTreeMap;

use orewyn::test::prelude::*;

/// How often the host called each plugin in a run of `steps` ticks with no player.
fn calls(steps: u64) -> BTreeMap<String, u64> {
    let scenario = Scenario::new().plugin_under_test().every_tick();
    let run = scenario.steps(steps).execute();
    match run {
        Ok(run) => run.calls,
        Err(why) => {
            assert!(why.is_empty(), "{why}");
            BTreeMap::new()
        }
    }
}

/// The clock of `fallow:daylight`, which the world needs: one call every 100 ticks.
const CLOCK: &str = "fallow:daylight";

#[test]
fn no_plugin_is_called_in_a_tick_while_nobody_is_online() {
    // The runs differ by 100 ticks, so the clock wakes its plugin once in between.
    let (short, long) = (calls(40), calls(140));
    let woken: Vec<String> = long
        .iter()
        .filter_map(|(id, &n)| {
            let more = n.saturating_sub(short.get(id).copied().unwrap_or(0));
            let allowed = u64::from(id == CLOCK);
            (more != allowed).then(|| format!("{id}: {more} calls in 100 ticks"))
        })
        .collect();
    assert!(woken.is_empty(), "called with nobody online: {woken:#?}");
}
