//! The variants of amphibians.

use orewyn::chunks::mobs::{MobAttributes, MobSenses};

use super::alone;
use crate::AXOLOTL;
use crate::behaviour::{Amphibian, AmphibianMind};
use crate::foods::Foods;

#[test]
fn a_newborn_can_be_the_rare_variant_and_another_one_keeps_its_own() {
    let kind = Amphibian {
        rare_one_in: 1,
        ..AXOLOTL
    };
    let mut mind = AmphibianMind::new(kind, 1, &Foods::default());
    let parent = MobAttributes {
        speed: 1.0,
        jump: 0.42,
        health: 14.0,
        strength: 0,
    };
    let born = MobSenses {
        baby: true,
        parents: Some([parent; 2]),
        variant: Some("lucy"),
        ..alone()
    };
    assert_eq!(mind.variant(&born), Some("blue"));
    let grown = MobSenses {
        variant: Some("gold"),
        ..alone()
    };
    assert_eq!(mind.variant(&grown), None);
}
