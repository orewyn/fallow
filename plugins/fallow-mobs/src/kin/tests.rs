use alloc::vec;
use orewyn::chunks::Vec3;

use orewyn::chunks::mobs::MobAction;

use super::*;

const ALICE: u128 = 7;

fn fox(number: u64, x: f64, baby: bool) -> MobSense {
    MobSense {
        number,
        id: u128::from(number),
        kind: "fox".into(),
        feet: [x, 64.0, 0.5].into(),
        baby,
        ..MobSense::default()
    }
}

fn batch(mobs: Vec<MobSense>) -> MobBatch {
    MobBatch {
        players: vec![MobPlayer {
            id: ALICE,
            feet: [0.5, 64.0, 0.5].into(),
            eye_y: 65.6,
            held: [None, None],
            frightening: false,
            harmless: false,
        }],
        mobs,
        ..MobBatch::default()
    }
}

#[test]
fn a_fox_is_frightened_by_a_player_who_does_not_sneak() {
    let mut near = batch(vec![fox(1, 4.5, false)]);
    Kin::default().alarm(&mut near, &[ALICE]);
    assert_eq!(near.mobs[0].threat, None);
    Kin::default().alarm(&mut near, &[]);
    assert_eq!(near.mobs[0].threat, Some(Vec3::new(0.5, 64.0, 0.5)));
}

#[test]
fn a_cub_trusts_whoever_fed_its_parents() {
    let mut kin = Kin::default();
    let love = |number, x| MobSense {
        in_love: true,
        ..fox(number, x, false)
    };
    let mut parents = batch(vec![love(1, 3.5), love(2, 4.5)]);
    kin.alarm(&mut parents, &[]);
    let answers = [MobAnswer {
        number: 1,
        action: MobAction {
            mate: Some(2),
            ..MobAction::facing(0.0)
        },
    }];
    assert_eq!(kin.born(&parents, &answers), []);
    let mut family = batch(vec![fox(1, 3.5, false), fox(3, 4.0, true)]);
    assert_eq!(kin.born(&family, &[]), [(3, vec![ALICE])]);
    kin.alarm(&mut family, &[]);
    // The cub stays; its parent runs.
    assert_eq!(family.mobs[1].threat, None);
    assert!(family.mobs[0].threat.is_some());
}
