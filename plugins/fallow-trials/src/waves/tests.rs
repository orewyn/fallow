//! A whole fight in a room that is not a world.

use alloc::vec::Vec;

use serde_json::json;

use super::tick;
use crate::config::{Config, FullConfig};
use crate::data::{Mob, Spawner};
use crate::room::{Block, Cue, Offer, Phase, Room};

#[derive(Default)]
struct Fake {
    now: u64,
    players: Vec<u128>,
    omen: bool,
    alive: Vec<u32>,
    spawned: u32,
    ejected: Vec<alloc::string::String>,
    items: u32,
}

impl Room for Fake {
    fn now(&self) -> u64 {
        self.now
    }
    fn allowed(&mut self) -> bool {
        true
    }
    fn looks(&self) -> bool {
        self.now.is_multiple_of(20)
    }
    fn players(&mut self, _: bool) -> Vec<u128> {
        self.players.clone()
    }
    fn take_omen(&mut self, _: &[u128]) -> bool {
        self.omen
    }
    fn spawn(&mut self, _: &Config, _: Offer<'_>) -> Option<u32> {
        self.spawned += 1;
        self.alive.push(self.spawned);
        Some(self.spawned)
    }
    fn gone(&mut self, mob: u32) -> bool {
        !self.alive.contains(&mob)
    }
    fn discard(&mut self, mob: u32) {
        self.alive.retain(|&m| m != mob);
    }
    fn eject(&mut self, table: &str) {
        self.ejected.push(table.into());
    }
    fn drop_item(&mut self, _: &str, _: &[Mob], _: &[u128]) -> bool {
        self.items += 1;
        true
    }
    fn cue(&mut self, _: Cue) {}
    fn below(&mut self, _: u64) -> u64 {
        0
    }
}

fn zombies() -> FullConfig {
    let config = json!({
        "simultaneous_mobs": 3, "ticks_between_spawn": 20,
        "spawn_potentials": [{"data": {"entity": {"id": "minecraft:zombie"}}, "weight": 1}],
        "loot_tables_to_eject": [{"data": "a:key", "weight": 1}],
    });
    let entity = json!({"normal_config": config, "ominous_config": config,
        "target_cooldown_length": 200});
    FullConfig::read(&entity, |_| None)
}

/// Runs `ticks` ticks, killing all mobs when `kill` says so.
fn run(spawner: &mut Spawner, block: &mut Block, room: &mut Fake, ticks: u64, kill: bool) {
    for _ in 0..ticks {
        room.now += 1;
        if kill {
            room.alive.clear();
        }
        tick(spawner, block, &zombies(), room);
    }
}

fn start(players: &[u128]) -> (Spawner, Block, Fake) {
    let block = Block {
        phase: Phase::Inactive,
        ominous: false,
    };
    let room = Fake {
        now: 1000,
        players: players.into(),
        ..Fake::default()
    };
    (Spawner::default(), block, room)
}

#[test]
fn waves_grow_with_the_players() {
    for (players, at_once, total) in [(&[1][..], 3, 6), (&[1, 2, 3], 5, 10)] {
        let (mut spawner, mut block, mut room) = start(players);
        run(&mut spawner, &mut block, &mut room, 400, false);
        assert_eq!(room.alive.len(), at_once);
        while block.phase == Phase::Active {
            run(&mut spawner, &mut block, &mut room, 20, true);
            assert!(room.now < 5000);
        }
        assert_eq!(room.spawned, total);
    }
}

#[test]
fn a_beaten_fight_pays_each_player_and_rests() {
    let (mut spawner, mut block, mut room) = start(&[1, 2]);
    while block.phase != Phase::Cooldown {
        run(&mut spawner, &mut block, &mut room, 1, true);
        assert!(room.now < 2000, "{:?}", block.phase);
    }
    assert_eq!(room.ejected, ["a:key", "a:key"]);
    room.players.clear();
    run(&mut spawner, &mut block, &mut room, 200, false);
    assert_eq!(block.phase, Phase::WaitingForPlayers);
}

#[test]
fn an_omen_starts_the_fight_again() {
    let (mut spawner, mut block, mut room) = start(&[1]);
    run(&mut spawner, &mut block, &mut room, 200, false);
    let first = room.alive.clone();
    room.omen = true;
    run(&mut spawner, &mut block, &mut room, 400, false);
    assert!(block.ominous && room.items > 0);
    assert!(room.alive.iter().all(|m| !first.contains(m)));
}
