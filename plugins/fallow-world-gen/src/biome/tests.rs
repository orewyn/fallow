//! The biome search.

use super::{BiomeSource, SearchMemory, TargetPoint, quantize};
use crate::fs::Path;
use crate::random::{LegacyRandom, RandomSource};

fn vanilla_dir() -> crate::fs::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1")
}

pub(super) fn source() -> BiomeSource {
    let path = vanilla_dir().join("reports/biome_parameters/overworld.json");
    let text = crate::fs::read_to_string(path).expect("run `cargo xtask extract-data`");
    let json: serde_json::Value = serde_json::from_str(&text).expect("json");
    BiomeSource::from_report(&json).expect("source")
}

#[test]
fn quantize_truncates_toward_zero() {
    assert_eq!(quantize(0.5), 5000);
    assert_eq!(quantize(-0.56789), -5678);
    assert_eq!(quantize(0.000_09), 0);
}

#[test]
fn a_hint_never_changes_the_biome() {
    let source = source();
    // The previous answer as the hint, over climates that are unrelated to each other.
    let mut hint = SearchMemory::default();
    let mut random = LegacyRandom::new(42);
    for _ in 0..2_000 {
        let target = TargetPoint {
            values: core::array::from_fn(|_| {
                i64::from(random.next_int_between_inclusive(-20_000, 20_000))
            }),
        };
        let fresh = source.find(target, &mut SearchMemory::default());
        assert_eq!(&**source.find_near(target, &mut hint), fresh, "{target:?}");
    }
}
