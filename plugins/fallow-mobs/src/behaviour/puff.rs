//! Puffing up and stinging, as a pufferfish of vanilla 26.4.1 does: with someone near it puffs
//! up in two steps, calms down in two, and while puffed up it stings whom it touches.
//!
//! `ponytail:` every player and mob is taken to be 0.6 wide and 1.8 high, and one is stung at a
//! time. A peaceful world's players scare none. Upgrade path: their boxes in the senses.

use alloc::vec;
use alloc::vec::Vec;
use orewyn::chunks::Vec3;

use orewyn::chunks::StatusEffect;
use orewyn::chunks::mobs::{MobAction, MobAttack, MobHit, MobLooks, MobSenses, MobTarget};

/// The mobs that scare none and are not stung: vanilla's `not_scary_for_pufferfish`.
const CALM: [&str; 14] = [
    "cod",
    "dolphin",
    "elder_guardian",
    "glow_squid",
    "guardian",
    "nautilus",
    "pufferfish",
    "salmon",
    "squid",
    "sulfur_cube",
    "tadpole",
    "tropical_fish",
    "turtle",
    "zombie_nautilus",
];
/// Half the width and the height of whom it takes notice of.
const HALF_WIDTH: f64 = 0.3;
const HEIGHT: f64 = 1.8;
/// How far to each side and up and down from its box someone scares it, a mob touches it, and
/// a player does, who reaches farther.
const SCARE: [f64; 2] = [2.0, 2.0];
const MOB_TOUCH: [f64; 2] = [0.3, 0.3];
const PLAYER_TOUCH: [f64; 2] = [1.0, 0.5];
/// The ticks with someone near before the second step.
const SECOND: u32 = 40;
/// The ticks alone before it takes each step back.
const HALF: u32 = 60;
const SMALL: u32 = 100;
/// The ticks between two stings: a target takes no new harm before.
const BETWEEN: u32 = 10;
/// The ticks of poison for each step.
const POISON: i32 = 60;

/// How puffed up one pufferfish is.
#[derive(Debug, Default)]
pub(super) struct Puff {
    state: u8,
    /// What clients were last told. A new mind tells them at once, for a saved mob may show
    /// another state.
    told: Option<u8>,
    inflating: u32,
    deflating: u32,
    wait: u32,
    stings: u32,
    stinging: bool,
}

impl Puff {
    /// One tick: how puffed up it is, and whom it stings, in `action`.
    pub(super) fn tick(&mut self, senses: &MobSenses<'_>, action: &mut MobAction) {
        self.swell(!near(senses, SCARE, SCARE).is_empty());
        if self.told != Some(self.state) {
            self.told = Some(self.state);
            action.looks = MobLooks::default().number("puff_state", self.state.into());
        }
        self.sting(senses, action);
    }

    fn swell(&mut self, scared: bool) {
        if !scared {
            self.inflating = 0;
        } else if self.inflating == 0 {
            (self.inflating, self.deflating) = (1, 0);
        }
        if self.inflating > 0 {
            if self.state == 0 {
                self.state = 1;
            } else if self.inflating > SECOND {
                self.state = 2;
            }
            self.inflating = self.inflating.saturating_add(1);
        } else if self.state > 0 {
            let after = if self.state == 2 { HALF } else { SMALL };
            if self.deflating > after {
                self.state -= 1;
            }
            self.deflating = self.deflating.saturating_add(1);
        }
    }

    fn sting(&mut self, senses: &MobSenses<'_>, action: &mut MobAction) {
        self.wait = self.wait.saturating_sub(1);
        let touching = if self.state == 0 {
            Vec::new()
        } else {
            near(senses, PLAYER_TOUCH, MOB_TOUCH)
        };
        if touching.is_empty() {
            if core::mem::take(&mut self.stinging) {
                action.target = MobTarget::Nobody;
            }
            return;
        }
        let at = usize::try_from(self.stings).unwrap_or(0) % touching.len();
        let Some(&victim) = touching.get(at).filter(|_| self.wait == 0) else {
            return;
        };
        (self.wait, self.stinging) = (BETWEEN, true);
        self.stings = self.stings.wrapping_add(1);
        action.target = MobTarget::Entity(victim);
        action.attack = Some(MobAttack::Hit(MobHit {
            damage: f32::from(1 + self.state),
            effects: vec![StatusEffect {
                name: "poison".into(),
                amplifier: 0,
                duration: POISON * i32::from(self.state),
            }],
        }));
    }
}

/// The players within `players` of its box, and the mobs within `mobs` that are no water
/// animals.
fn near(senses: &MobSenses<'_>, players: [f64; 2], mobs: [f64; 2]) -> Vec<u128> {
    let within = |feet: Vec3, [side, up]: [f64; 2]| {
        let [width, height, _] = senses.size.map(f64::from);
        let reach = width / 2.0 + side + HALF_WIDTH;
        let Vec3 { x, y, z } = senses.feet;
        (feet.x - x).abs() <= reach
            && (feet.z - z).abs() <= reach
            && feet.y <= y + height + up
            && feet.y + HEIGHT >= y - up
    };
    let people = senses.players.iter().filter(|p| !p.harmless);
    let others = senses.near.iter();
    let others = others.filter(|m| !CALM.contains(&m.kind.as_str()));
    people
        .filter(|p| within(p.feet, players))
        .map(|p| p.id)
        .chain(others.filter(|m| within(m.feet, mobs)).map(|m| m.id))
        .collect()
}
