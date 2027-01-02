//! Vanilla's sculk sensor: inactive until a vibration reaches it, active for 30 ticks with a
//! redstone signal by the distance, then 10 ticks of cooldown. It listens only while inactive.

use alloc::collections::BTreeMap;
use alloc::format;

use orewyn::blocks::Level;
use orewyn::prelude::*;
use orewyn::vibrations::{Heard, Listener, Vibration};

use crate::ears::{Ears, Place};

const PHASE: &str = "sculk_sensor_phase";
const ACTIVE_TICKS: u32 = 30;
const COOLDOWN_TICKS: u32 = 10;
/// How many blocks far a sensor hears.
const RANGE: u8 = 8;

/// The redstone signal of a vibration made `distance` blocks away: 15 next to the sensor,
/// less the farther it was, and at least 1.
fn signal(distance: f64) -> u8 {
    let per_block = f64::from(15.0_f32 / f32::from(RANGE));
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a distance is not negative and a cast saturates, which floors the product"
    )]
    let lost = (per_block * distance) as u8;
    15_u8.saturating_sub(lost).max(1)
}

const fn place(world: WorldHandle, at: BlockPos) -> Place {
    (world, [at.x, at.y, at.z])
}

/// Whether the state has the property at that value.
fn is(ctx: &Ctx, state: BlockState, property: &str, value: &str) -> bool {
    ctx.with_property(state, property, value)
        .is_ok_and(|with| with == state)
}

fn sound(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, name: &str) {
    let Some(state) = level.get(at) else { return };
    if is(ctx, state, "waterlogged", "true") {
        return;
    }
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        reason = "a pitch needs no precision"
    )]
    let pitch = 0.8 + (level.random(at).next_u64() % 1000) as f32 / 5000.0;
    let sound = Sound::new(name)
        .category(SoundCategory::Block)
        .pitch(pitch);
    let centre = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
    // A sensor that cannot be heard by players works all the same.
    let _ = ctx.play_sound_at(level.world(), &sound, centre);
}

/// Puts the sensor in `phase` with the signal `power`, and schedules its next tick.
fn enter(
    ctx: &Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    (phase, power): (&str, u8),
    ticks: Option<u32>,
) -> Result<(), Error> {
    let Some(state) = level.get(at) else {
        return Ok(());
    };
    let state = ctx.with_property(state, PHASE, phase)?;
    let state = ctx.with_property(state, "power", &format!("{power}"))?;
    level.set(at, state)?;
    ticks.map_or(Ok(()), |ticks| level.schedule(at, ticks, 0))
}

/// The sculk sensors that listen.
#[derive(Default)]
pub struct Sensors {
    ears: Ears,
    /// The signal of the sensors that heard something and have not had their tick since.
    woken: BTreeMap<Place, u8>,
}

impl Sensors {
    /// The tick of a sensor: one that heard something wakes, and one that is inactive and
    /// does not listen yet starts to.
    ///
    /// # Errors
    /// When the block cannot be changed.
    pub fn tick(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
    ) -> Result<(), Error> {
        let here = place(level.world(), at);
        if let Some(power) = self.woken.remove(&here) {
            return self.wake(ctx, level, at, power);
        }
        if self.ears.listens(here)
            || !level
                .get(at)
                .is_some_and(|s| is(ctx, s, PHASE, "inactive"))
        {
            return Ok(());
        }
        let number = self.ears.free();
        // ponytail: a plugin has 4,096 listeners, and a sensor past them tries again in each
        // tick. Upgrade path: keep only the sensors nearest to players.
        if ctx
            .set_listeners(here.0, &[Listener::block(number, at)])
            .is_ok()
        {
            self.ears.add(here, number);
        }
        Ok(())
    }

    /// What the listeners heard: each sensor wakes in its next tick, since only a hook of a
    /// block changes blocks at once.
    pub fn heard(&mut self, heard: &[Heard]) {
        for h in heard {
            // Vanilla's sensor does not hear itself being placed or broken.
            let own = h.distance < 0.5
                && matches!(
                    h.vibration,
                    Vibration::BlockPlace | Vibration::BlockDestroy
                );
            if let Some(place) = self.ears.place(h.listener).filter(|_| !own) {
                self.woken.insert(place, signal(h.distance));
            }
        }
    }

    /// Something is on top of the sensor, which wakes it even when it sneaks.
    ///
    /// # Errors
    /// When the block cannot be changed.
    pub fn stepped_on(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        who: &HitTarget,
    ) -> Result<(), Error> {
        if matches!(who, HitTarget::Entity(entity) if entity.kind == "warden") {
            return Ok(());
        }
        self.wake(ctx, level, at, 15)
    }

    fn wake(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        power: u8,
    ) -> Result<(), Error> {
        if !level
            .get(at)
            .is_some_and(|s| is(ctx, s, PHASE, "inactive"))
        {
            return Ok(());
        }
        self.removed(ctx, level, at)?;
        enter(ctx, level, at, ("active", power), Some(ACTIVE_TICKS))?;
        sound(ctx, level, at, "block.sculk_sensor.clicking");
        Ok(())
    }

    /// The scheduled tick: from active to cooldown, and from cooldown to inactive.
    ///
    /// # Errors
    /// When the block cannot be changed.
    pub fn advance(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
    ) -> Result<(), Error> {
        let Some(state) = level.get(at) else {
            return Ok(());
        };
        if is(ctx, state, PHASE, "active") {
            return enter(ctx, level, at, ("cooldown", 0), Some(COOLDOWN_TICKS));
        }
        if is(ctx, state, PHASE, "cooldown") {
            enter(ctx, level, at, ("inactive", 0), None)?;
            sound(ctx, level, at, "block.sculk_sensor.clicking_stop");
        }
        Ok(())
    }

    /// The sensor at `at` no longer listens.
    ///
    /// # Errors
    /// When the listener cannot be taken away.
    pub fn removed(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
    ) -> Result<(), Error> {
        let here = place(level.world(), at);
        self.woken.remove(&here);
        match self.ears.remove(here) {
            Some(number) => ctx.remove_listeners(&[number]),
            None => Ok(()),
        }
    }

    /// A chunk left memory, or with `None` a whole world was reset: its sensors are
    /// found again by their tick.
    ///
    /// # Errors
    /// When the world is not found or the listeners cannot be taken away.
    pub fn left(
        &mut self,
        ctx: &mut Ctx,
        world: &str,
        chunk: Option<ChunkPos>,
    ) -> Result<(), Error> {
        let world = ctx.world(world)?;
        let gone = |(w, [x, _, z]): Place| {
            w == world && chunk.is_none_or(|c| c.x == x >> 4 && c.z == z >> 4)
        };
        self.woken.retain(|&place, _| !gone(place));
        let numbers = self.ears.take(gone);
        if numbers.is_empty() {
            return Ok(());
        }
        ctx.remove_listeners(&numbers)
    }
}

#[cfg(test)]
mod tests {
    use super::signal;

    #[test]
    fn the_signal_falls_with_the_distance() {
        let at = [0.0, 1.0, 2.0, 5.0, 7.9, 8.0, 40.0].map(signal);
        assert_eq!(at, [15, 14, 12, 6, 1, 1, 1]);
    }
}
