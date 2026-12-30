//! The recorded circuit cases of vanilla in `tests/vanilla`, each played on an instance of its
//! own with the plugin, and compared on every tick.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreachable,
    reason = "a test fails loudly"
)]

mod case;
mod play;
mod queries;

use std::collections::BTreeMap;
use std::fs;
use std::num::NonZero;
use std::panic::{self, AssertUnwindSafe};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

/// The cases that need blocks the plugin does not claim yet (fallow#13), and what they need.
/// A case that passes must leave the list.
const UNCLAIMED: &[(&str, &str)] = &[
    ("bell_powered", "bells"),
    (
        "comparator_reads_containers",
        "comparators that read containers",
    ),
    ("detector_rail", "detector rails and carts"),
    ("lamp_trapdoor_gate_tnt", "TNT"),
    ("lectern_pages", "lecterns"),
    ("note_block_instruments", "note blocks"),
    ("note_block_powered", "note blocks"),
    ("piston_broken_while_extended", "pistons"),
    ("piston_extend_retract", "pistons"),
    ("piston_flying_machine", "pistons"),
    ("piston_glazed_terracotta", "pistons"),
    ("piston_honey", "pistons"),
    ("piston_immovable", "pistons"),
    ("piston_limit_of_twelve", "pistons"),
    ("piston_moves_redstone", "pistons"),
    ("piston_observer_machine", "pistons"),
    ("piston_pops_blocks", "pistons"),
    ("piston_quasi_and_update_needed", "pistons"),
    ("piston_repowered_while_moving", "pistons"),
    ("piston_short_pulse", "pistons"),
    ("piston_slime_branches", "pistons"),
    ("piston_slime_loops", "pistons"),
    ("piston_up_and_down", "pistons"),
    ("piston_waterlogged", "pistons"),
    ("piston_zero_tick", "pistons"),
    ("target", "targets"),
    ("tripwire", "tripwire"),
];

/// The cases of claimed blocks that differ from vanilla today, and the issue that says how.
/// A case that passes must leave the list.
const DIFFERS: &[(&str, &str)] = &[
    ("comparator_clock", "fallow#630"),
    ("comparator_compare", "fallow#630"),
    ("comparator_subtract", "fallow#630"),
    ("copper_bulbs", "fallow#630"),
    ("dust_steps_and_corners", "fallow#630"),
    ("observer_clock", "fallow#630"),
    ("observer_pulses", "fallow#630"),
    ("powered_rails", "fallow#630"),
    ("pressure_plates", "fallow#630"),
    ("rail_junction", "fallow#630"),
    ("repeater_clock", "fallow#630"),
    ("repeater_delays", "one tick late (orewyn#3402)"),
    ("repeater_priority", "one tick late (orewyn#3402)"),
    ("rs_latch", "fallow#630"),
    ("short_pulse_is_stretched", "one tick late (orewyn#3402)"),
    ("torch_burnout_waits", "fallow#630"),
    ("torch_clock_burns_out", "fallow#630"),
    ("torch_inverter", "fallow#630"),
    ("zero_tick_pulses", "fallow#630"),
];

#[test]
fn every_recorded_circuit_matches_vanilla_on_every_tick() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/vanilla");
    let mut names: Vec<String> = fs::read_dir(root.join("cases"))
        .unwrap()
        .map(|e| {
            e.unwrap()
                .path()
                .file_stem()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    assert!(!names.is_empty(), "no cases");
    let rules = queries::Rules::load();
    let next = AtomicUsize::new(0);
    let wrong = Mutex::new(BTreeMap::new());
    let workers = thread::available_parallelism().map_or(1, NonZero::get);
    thread::scope(|scope| {
        for worker in 0..workers {
            // A scenario keeps its files under the name of its thread.
            thread::Builder::new()
                .name(format!("recorded-{worker}"))
                .spawn_scoped(scope, || {
                    while let Some(name) = names.get(next.fetch_add(1, Ordering::Relaxed)) {
                        if let Some(found) = verdict(&root, name, &rules) {
                            wrong.lock().unwrap().insert(name, found);
                        }
                    }
                })
                .unwrap();
        }
    });
    let wrong: Vec<String> = wrong
        .into_inner()
        .unwrap()
        .into_iter()
        .map(|(name, found)| format!("{name}: {found}"))
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// What is wrong with the case `name`, if anything: a difference from vanilla, or a place on
/// the list that it no longer needs.
fn verdict(root: &Path, name: &str, rules: &queries::Rules) -> Option<String> {
    let case = case::Case::read(root, name);
    // A case that the harness cannot run traps or panics rather than differs.
    let found = panic::catch_unwind(AssertUnwindSafe(|| play::difference(&case, rules)))
        .unwrap_or_else(|_| Some("the run failed".to_owned()));
    let mut lists = UNCLAIMED.iter().chain(DIFFERS);
    let listed = lists.any(|(listed, _)| *listed == name);
    match (found, listed) {
        (Some(found), false) => Some(found),
        (None, true) => Some("passes, so take it off the list".to_owned()),
        _ => None,
    }
}
