//! The recorded cases of vanilla in `tests/vanilla`.
//! `cargo xtask record fallow-crafting --accept-eula` records them.

use crate::data::item_id;

#[test]
fn every_recorded_case_matches_vanilla() {
    fallow_recorded::every_case_matches_vanilla(env!("CARGO_MANIFEST_DIR"), &item_id);
}
