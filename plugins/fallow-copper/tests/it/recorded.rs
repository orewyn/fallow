//! The recorded cases of vanilla in `tests/vanilla`.
//! `cargo xtask record fallow-copper --accept-eula` records them.

#[test]
fn every_recorded_case_matches_vanilla() {
    // No case of copper has a container, so no number of an item is asked for.
    fallow_recorded::every_case_matches_vanilla(env!("CARGO_MANIFEST_DIR"), &|_| -1);
}
