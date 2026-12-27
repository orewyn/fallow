//! The recorded cases of vanilla in `tests/vanilla`.
//! `cargo xtask record fallow-growth --accept-eula` records them.

#[test]
fn every_recorded_case_matches_vanilla() {
    fallow_recorded::every_case_matches_vanilla(env!("CARGO_MANIFEST_DIR"), &|item| {
        unreachable!("no case of growth has a container, so none holds {item}")
    });
}
