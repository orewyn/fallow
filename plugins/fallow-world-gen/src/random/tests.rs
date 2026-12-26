//! The seeds and bounds of the random sources.

use super::{LegacyRandom, RandomSource, XoroshiroRandom, java_string_hash, seed_from_text};

#[test]
fn position_seed_and_string_hash_match_vanilla() {
    assert_eq!(super::get_seed(10, -64, -300_000), -124_334_147_569_359);
    assert_eq!(super::get_seed(-7, 300, 123_456_789), 41_048_933_864_070);
    assert_eq!(java_string_hash("minecraft:terrain"), 1_657_813_608);
    assert_eq!(java_string_hash("aquifer"), -760_080_817);
    assert_eq!(java_string_hash(""), 0);
    assert_eq!(java_string_hash("é😀"), 1_996_812);
}

#[test]
fn seed_text_is_a_number_or_its_hash() {
    assert_eq!(seed_from_text("12345"), Some(12345));
    assert_eq!(seed_from_text("-7"), Some(-7));
    assert_eq!(seed_from_text("aquifer"), Some(-760_080_817));
    assert_eq!(seed_from_text(""), None);
}

#[test]
fn bounded_values_stay_in_range() {
    let mut l = LegacyRandom::new(3);
    let mut x = XoroshiroRandom::new(3);
    for bound in [1, 2, 3, 7, 16, 100, 1 << 30, i32::MAX] {
        for _ in 0..50 {
            assert!((0..bound).contains(&l.next_int_bounded(bound)));
            assert!((0..bound).contains(&x.next_int_bounded(bound)));
        }
    }
}
