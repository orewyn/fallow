use alloc::vec;

use orewyn::chunks::mobs::MobAction;

use super::*;

fn mob(number: u64, kind: &str) -> MobSense {
    MobSense {
        number,
        id: u128::from(number),
        kind: kind.into(),
        ..MobSense::default()
    }
}

#[test]
fn only_one_that_digs_is_told_of_a_place() {
    let mut batch = MobBatch {
        mobs: vec![mob(20, "sniffer"), mob(40, "cow")],
        ..MobBatch::default()
    };
    scent(&mut batch, 0, |places| places.first().copied());
    let told: Vec<bool> = batch.mobs.iter().map(|m| m.forage.is_some()).collect();
    assert_eq!(told, [true, false]);
}

#[test]
fn two_parents_give_one_egg_and_then_rest() {
    let batch = MobBatch {
        mobs: vec![mob(1, "sniffer"), mob(2, "sniffer")],
        ..MobBatch::default()
    };
    let mated = |number, mate| MobAnswer {
        number,
        action: MobAction {
            mate: Some(mate),
            ..MobAction::facing(0.0)
        },
    };
    let mut eggs = Eggs::default();
    let mut answers = [mated(1, 2), mated(2, 1)];
    let dropped = eggs.take(&batch, &mut answers, 0);
    assert_eq!(dropped.len(), 1);
    assert_eq!(dropped[0].item, "minecraft:sniffer_egg");
    assert!(answers.iter().all(|a| a.action.mate.is_none()));
    assert!(eggs.take(&batch, &mut [mated(1, 2)], REST - 1).is_empty());
    assert_eq!(eggs.take(&batch, &mut [mated(1, 2)], REST).len(), 1);
}
