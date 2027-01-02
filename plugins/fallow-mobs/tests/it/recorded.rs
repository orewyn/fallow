//! The recorded cases of vanilla, each on an instance with the plugin.

#[test]
fn every_case_matches_vanilla() {
    fallow_recorded::every_case_matches_vanilla(env!("CARGO_MANIFEST_DIR"), &|_| 0);
}
