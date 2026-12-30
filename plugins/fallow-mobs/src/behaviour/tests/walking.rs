//! How a mob keeps its way and follows its leash.

use super::*;

#[test]
fn a_walking_mob_keeps_its_way_while_it_looks_behind() {
    let behind = [MobPlayer {
        harmless: false,
        held: [None, None],
        frightening: false,
        ..holding("", -3.5)
    }];
    let mut floor = Floor::default();
    let mut mind = Mind::new(ANIMAL, 7, &Foods::default());
    let mut yaw = 0.0;

    for _ in 0..4_000 {
        let senses = MobSenses {
            yaw,
            players: &behind,
            ..alone()
        };
        let action = mind.tick(senses, &mut floor);
        yaw = action.yaw;
        if action.drive.ahead > 0.0 {
            let BlockPos { x, z, .. } = floor.asked.last().copied().unwrap_or_default();
            #[allow(clippy::cast_possible_truncation, reason = "an angle fits")]
            let way = libm::atan2(f64::from(z), f64::from(x)).to_degrees() as f32 - 90.0;
            let off = super::super::look::wrap(action.yaw - way);
            assert!(off.abs() < 0.1, "{off}");
        }
    }
}

#[test]
fn a_leashed_mob_walks_after_its_holder_and_stays_when_near() {
    for (x, walks) in [(8.5, true), (1.5, false)] {
        let mut floor = Floor::default();
        let mut mind = Mind::new(ANIMAL, 7, &Foods::default());
        for _ in 0..400 {
            let senses = MobSenses {
                leash: Some([x, 63.0, 0.5].into()),
                ..alone()
            };
            mind.tick(senses, &mut floor);
        }
        // It strolls nowhere else.
        assert!(
            floor.asked.iter().all(|&at| at == [8, 63, 0].into()),
            "{:?}",
            floor.asked
        );
        assert_eq!(!floor.asked.is_empty(), walks);
    }
}
