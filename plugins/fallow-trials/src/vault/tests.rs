//! The states of a vault, one tick at a time.

use alloc::vec::Vec;

use orewyn::items::Item;
use orewyn::nbt::{Compound, Tag};

use super::{Config, Cue, Machine, Room, State, Vault};

#[derive(Default)]
struct Fake {
    now: u64,
    near: Vec<u128>,
    ejected: Vec<Item>,
    cues: Vec<Cue>,
}

impl Room for Fake {
    fn now(&self) -> u64 {
        self.now
    }
    fn near(&mut self, _: f64) -> Vec<u128> {
        self.near.clone()
    }
    fn show(&mut self, _: &str) -> Option<Item> {
        Some(Item::new("minecraft:emerald"))
    }
    fn eject(&mut self, item: &Item) {
        self.ejected.push(item.clone());
    }
    fn cue(&mut self, cue: Cue) {
        self.cues.push(cue);
    }
}

/// Ticks `ticks` times and gives the state it ends in.
fn run(vault: &mut Vault, room: &mut Fake, mut state: State, ticks: u64) -> State {
    let config = Config::default();
    for _ in 0..ticks {
        room.now += 1;
        let mut machine = Machine {
            vault: &mut *vault,
            config: &config,
            state,
            room: &mut *room,
        };
        machine.tick();
        state = machine.state;
    }
    state
}

#[test]
fn a_key_is_paid_once_for_each_player() {
    let (mut vault, mut room) = (Vault::default(), Fake::default());
    room.near = [1].into();
    assert_eq!(
        run(&mut vault, &mut room, State::Inactive, 1),
        State::Active
    );

    let config = Config::default();
    let key = Item::new("trial_key");
    let mut refused = None;
    let mut machine = Machine {
        vault: &mut vault,
        config: &config,
        state: State::Active,
        room: &mut room,
    };
    let ominous = Item::new("ominous_trial_key");
    assert_eq!(machine.accepts(1, &ominous, &mut refused), Some(false));
    assert_eq!(machine.accepts(1, &key, &mut refused), Some(true));
    let prize = [Item::new("diamond"), Item::new("apple")];
    machine.unlock(1, prize.into());
    let state = machine.state;

    // 14 ticks to unlock, 20 to open, 20 for each item.
    assert_eq!(run(&mut vault, &mut room, state, 80), State::Inactive);
    assert_eq!(room.ejected.len(), 2);
    assert!(room.ejected[0].is("apple"), "the last one comes first");
    assert!(vault.connected.is_empty());

    // Near another player it wakes, and does not pay the first again.
    room.near = [1, 2].into();
    assert_eq!(
        run(&mut vault, &mut room, State::Inactive, 40),
        State::Active
    );
    assert_eq!(vault.connected, [2]);
    let mut machine = Machine {
        vault: &mut vault,
        config: &config,
        state: State::Active,
        room: &mut room,
    };
    assert_eq!(machine.accepts(1, &key, &mut None), Some(false));
    assert_eq!(room.cues.last(), Some(&Cue::Paid));
}

#[test]
fn a_vault_is_saved_and_read() {
    let vault = Vault {
        display: Some(Item::new("minecraft:bow").damage(3)),
        connected: [7].into(),
        rewarded: [0x0123_4567_89ab_cdef_fedc_ba98_7654_3210].into(),
        resumes_at: 500,
        to_eject: [Item::new("minecraft:emerald").count(4)].into(),
        total: 2,
    };
    let mut entity = Compound::new();
    vault.write(&mut entity, &Config::default());
    assert_eq!(Vault::read(&entity), vault);
}

#[test]
fn a_config_without_a_key_takes_none() {
    let mut entity = Compound::new();
    assert_eq!(Config::of_entity(&entity), Config::default());
    entity.insert("config".into(), Tag::Compound(Compound::new()));
    assert_eq!(Config::of_entity(&entity).key, None);
}
