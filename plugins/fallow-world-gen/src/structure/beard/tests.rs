//! A column at a time against a block at a time.

use alloc::vec;

use super::{Beardifier, Rigid};
use crate::structure::data::Adaptation;
use crate::structure::geom::BBox;
use crate::structure::jigsaw::Junction;
use crate::volume::Volume;

#[test]
fn a_volume_gets_what_each_of_its_blocks_gets_alone() {
    let rigid = |min, max, adaptation| Rigid {
        bbox: BBox { min, max },
        adaptation,
        ground_level_delta: 1,
    };
    let beard = Beardifier::new(
        vec![
            rigid([0, 60, 0], [8, 70, 8], Adaptation::BeardThin),
            rigid([4, 50, -6], [20, 58, 3], Adaptation::BeardBox),
            rigid([-9, 66, 2], [-2, 90, 12], Adaptation::Bury),
            rigid([10, 40, 10], [14, 44, 14], Adaptation::Encapsulate),
        ],
        vec![Junction {
            x: 3,
            ground_y: 64,
            z: 5,
            delta_y: 0,
            other_rigid: false,
        }],
    )
    .expect("a beard");
    let volume = Volume::new([48, 64, 48], [-24, 32, -24]);
    let mut all = vec![0.0; volume.size()];
    beard.add_to(&volume, &mut all);
    let mut values = all.iter();
    for x in 0..volume.size_x {
        for z in 0..volume.size_z {
            for y in 0..volume.size_y {
                let at = [volume.block_x(x), volume.block_y(y), volume.block_z(z)];
                let mut one = [0.0];
                beard.add_to(&Volume::new([1, 1, 1], at), &mut one);
                assert_eq!(values.next(), Some(&one[0]), "{at:?}");
            }
        }
    }
    assert!(all.iter().any(|v| *v > 0.0) && all.iter().any(|v| *v < 0.0));
}
