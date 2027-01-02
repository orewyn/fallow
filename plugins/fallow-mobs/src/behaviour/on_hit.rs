//! What a bite gives besides its damage, by how hard the place is.

use alloc::vec;
use orewyn::chunks::Vec3;
use orewyn::prelude::Difficulty;

use orewyn::chunks::StatusEffect;
use orewyn::chunks::mobs::{MobAnswer, MobAttack, MobBatch, MobHit, MobSense};

use super::Animal;
use crate::Kind;

/// An effect that a bite with an empty hand gives.
#[derive(Debug, Clone, Copy)]
pub struct Gives {
    /// The effect, such as `minecraft:hunger`.
    pub effect: &'static str,
    /// How long it lasts.
    pub lasts: Lasts,
}

/// How the length of an effect follows from how hard the game is.
#[derive(Debug, Clone, Copy)]
pub enum Lasts {
    /// These ticks for each whole point of local difficulty.
    LocalPoint(i32),
    /// These ticks on normal and on hard, and none on easier.
    Difficulty {
        /// The ticks on normal.
        normal: i32,
        /// The ticks on hard.
        hard: i32,
    },
}

/// The animal and the gift of `mob`, when its bite gives an effect now.
fn biter(mob: &MobSense) -> Option<(Animal, Gives)> {
    let Some(Kind::Walks(animal)) = Kind::of(&mob.kind) else {
        return None;
    };
    let gives = animal.hostile?.gives?;
    mob.held.is_none().then_some((animal, gives))
}

/// Whether a bite of any mob of `batch` can give an effect.
#[must_use]
pub fn any_gives(batch: &MobBatch) -> bool {
    batch.mobs.iter().any(|mob| biter(mob).is_some())
}

/// Turns each bite of `answers` whose mob [`Gives`] an effect into a hit that gives it.
/// `local` is the local difficulty at a place and `difficulty` that of the world; each is
/// asked only for a bite that needs it.
pub fn bites_with_effects(
    batch: &MobBatch,
    answers: &mut [MobAnswer],
    mut local: impl FnMut(Vec3) -> f32,
    mut difficulty: impl FnMut() -> Difficulty,
) {
    let bites = answers
        .iter_mut()
        .filter(|a| a.action.attack == Some(MobAttack::Bite));
    for answer in bites {
        let Some(mob) = batch.mobs.iter().find(|m| m.number == answer.number) else {
            continue;
        };
        let Some((animal, gives)) = biter(mob) else {
            continue;
        };
        let duration = match gives.lasts {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a local difficulty is 0 to 6.75, and vanilla counts whole points"
            )]
            Lasts::LocalPoint(ticks) => ticks * local(mob.feet) as i32,
            Lasts::Difficulty { normal, hard } => match difficulty() {
                Difficulty::Normal => normal,
                Difficulty::Hard => hard,
                _ => 0,
            },
        };
        // Where it would last no time, the bite stays a bite.
        let Some(fights) = animal.fights.filter(|_| duration > 0) else {
            continue;
        };
        answer.action.attack = Some(MobAttack::Hit(MobHit {
            damage: fights.damage,
            effects: vec![StatusEffect {
                name: gives.effect.into(),
                amplifier: 0,
                duration,
            }],
        }));
    }
}
