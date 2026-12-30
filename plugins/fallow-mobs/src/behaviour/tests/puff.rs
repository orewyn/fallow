//! A pufferfish with someone near: when it puffs up, whom it stings and when it calms down.

use orewyn::chunks::mobs::{MobAction, MobAttack, MobHit, MobNear, MobSenses, MobTarget};
use orewyn::chunks::tag::Tag;

use super::super::FishMind;
use super::{Floor, MobMind, alone};

/// What a pufferfish does in each of `ticks` ticks with a mob of `kind` one block off.
fn ticks(mind: &mut FishMind, kind: Option<&str>, ticks: u32) -> alloc::vec::Vec<MobAction> {
    let near = kind.map(|kind| MobNear {
        id: 9,
        kind: kind.into(),
        feet: [1.2, 63.0, 0.5].into(),
        in_love: false,
    });
    let mut floor = Floor::default();
    (0..ticks)
        .map(|_| {
            let senses = MobSenses {
                size: [0.7, 0.7, 0.45],
                near: near.as_slice(),
                ..alone()
            };
            mind.tick(senses, &mut floor)
        })
        .collect()
}

fn states(actions: &[MobAction]) -> alloc::vec::Vec<(usize, i32)> {
    let told = actions.iter().enumerate();
    told.filter_map(|(at, a)| match a.looks.values().get("puff_state") {
        Some(&Tag::Int(state)) => Some((at, state)),
        _ => None,
    })
    .collect()
}

#[test]
fn it_puffs_up_in_two_steps_and_calms_down_in_two() {
    let mut mind = FishMind::puffing(1);
    assert_eq!(states(&ticks(&mut mind, None, 5)), [(0, 0)]);
    assert_eq!(
        states(&ticks(&mut mind, Some("pig"), 50)),
        [(0, 1), (40, 2)]
    );
    assert_eq!(states(&ticks(&mut mind, None, 120)), [(61, 1), (101, 0)]);
}

#[test]
fn it_stings_a_mob_that_touches_it_once_in_ten_ticks() {
    let mut mind = FishMind::puffing(1);
    let actions = ticks(&mut mind, Some("pig"), 25);
    let stings = actions.iter().filter(|a| a.attack.is_some()).count();
    assert_eq!(stings, 3);
    let first = actions.first().expect("a tick");
    assert_eq!(first.target, MobTarget::Entity(9));
    let Some(MobAttack::Hit(MobHit { damage, effects })) = &first.attack else {
        panic!("no sting: {first:?}");
    };
    assert_eq!(damage.to_bits(), 2.0_f32.to_bits());
    assert_eq!((&*effects[0].name, effects[0].duration), ("poison", 60));
}

#[test]
fn another_water_animal_does_not_scare_it() {
    let mut mind = FishMind::puffing(1);
    let actions = ticks(&mut mind, Some("cod"), 50);
    assert_eq!(states(&actions), [(0, 0)]);
    assert!(actions.iter().all(|a| a.attack.is_none()));
}
