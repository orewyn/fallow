//! Schools: who follows whom, and when a fish goes its own way again.

use alloc::string::ToString;
use alloc::vec::Vec;

use orewyn::chunks::mobs::{MobBatch, MobPeer, MobSense};

use super::super::Schools;

/// The batch of cod or salmon that stand at `x`, each with its place among them as its ID.
fn shoal(kind: &str, at: &[f64]) -> MobBatch {
    let ids = 0..at.len() as u64;
    let peers = ids.clone().zip(at).map(|(id, &x)| MobPeer {
        id: id.into(),
        feet: [x, 0.0, 0.0].into(),
        baby: false,
        in_love: false,
    });
    let mobs = ids.zip(at).map(|(id, &x)| MobSense {
        number: id,
        seed: id,
        id: id.into(),
        kind: kind.to_string(),
        feet: [x, 0.0, 0.0].into(),
        ..MobSense::default()
    });
    MobBatch {
        peers: Vec::from([(kind.to_string(), peers.collect())]),
        mobs: mobs.collect(),
        ..MobBatch::default()
    }
}

/// How many of the fish follow one after `calls` batches.
fn followers(schools: &mut Schools, kind: &str, at: &[f64], calls: u32) -> usize {
    let mut batch = shoal(kind, at);
    for _ in 0..calls {
        batch = shoal(kind, at);
        schools.lead(&mut batch);
    }
    batch.mobs.iter().filter(|m| m.owner.is_some()).count()
}

#[test]
fn fish_near_each_other_get_one_leader_and_lose_them_far_off() {
    let mut schools = Schools::default();
    let near = [0.0, 2.0, 4.0, 6.0];
    assert_eq!(followers(&mut schools, "cod", &near, 100), 0);
    assert_eq!(followers(&mut schools, "cod", &near, 200), 3);
    let apart = [0.0, 30.0, 60.0, 90.0];
    assert_eq!(followers(&mut schools, "cod", &apart, 1), 0);
}

#[test]
fn a_school_of_salmon_holds_five() {
    let mut schools = Schools::default();
    let near = [0.0; 7];
    // The five of one school have four followers, and the two left over one.
    assert_eq!(followers(&mut schools, "salmon", &near, 600), 5);
}
