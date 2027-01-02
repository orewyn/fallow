//! The wool of a sheep, as vanilla does it: a player dyes it, and a lamb takes the mix of the
//! colours of its parents. A lamb of two colours that make none has that of one parent, which
//! Orewyn gives it.
//!
//! `ponytail:` the mixes are those of vanilla's recipes, so a data pack's dye recipes do not
//! change them. Upgrade path: ask `Ctx::crafting_recipe` once the vanilla recipes are sure to
//! be on.

use fallow_nearby::hear_but;
use orewyn::Uuid;
use orewyn::chunks::mobs::{ClickAnswer, MobAnswer, MobBatch, MobSense};
use orewyn::prelude::*;

use crate::behaviour::DYES;

/// The two colours that make a third, as two dyes do in a crafting grid.
const MIXES: [([&str; 2], &str); 9] = [
    (["red", "yellow"], "orange"),
    (["purple", "pink"], "magenta"),
    (["blue", "white"], "light_blue"),
    (["green", "white"], "lime"),
    (["red", "white"], "pink"),
    (["black", "white"], "gray"),
    (["gray", "white"], "light_gray"),
    (["blue", "green"], "cyan"),
    (["blue", "red"], "purple"),
];

/// The colour that `a` and `b` make, in either order.
fn mix(a: &str, b: &str) -> Option<&'static str> {
    let made = MIXES.iter().find(|(of, _)| *of == [a, b] || *of == [b, a]);
    made.map(|&(_, made)| made)
}

/// The dyes that a mob of the type answers a click with.
pub(crate) fn clicks(kind: &str) -> Vec<String> {
    let dyes = (kind == "sheep").then(|| DYES.map(|d| ["minecraft:", d, "_dye"].concat()));
    dyes.map(Vec::from).unwrap_or_default()
}

/// The colour of the dye `item`.
fn dye(item: &str) -> Option<&'static str> {
    let name = item.strip_prefix("minecraft:")?.strip_suffix("_dye")?;
    DYES.into_iter().find(|&d| d == name)
}

/// The colour that a click gives the sheep: none for one that is shorn or has it already.
fn dyed(mob: &MobSense) -> Option<&'static str> {
    let color = dye(&mob.clicked.as_ref()?.item)?;
    (!mob.sheared && mob.color.as_deref() != Some(color)).then_some(color)
}

/// Gives each sheep of `batch` its new colour in `answers`: the dye that a player holds to
/// it, or else the mix of a new lamb.
///
/// # Errors
///
/// When the instance does not say who dyed, or cannot play the sound.
pub fn colour_wool(
    ctx: &mut Ctx,
    world: WorldHandle,
    batch: &MobBatch,
    answers: &mut [MobAnswer],
) -> Result<(), Error> {
    for mob in batch.mobs.iter().filter(|m| m.kind == "sheep") {
        let by_player = dyed(mob);
        let born = (mob.parent_colors.as_ref()).and_then(|[a, b]| mix(a, b));
        let Some(color) = by_player.or(born) else {
            continue;
        };
        let Some(found) = answers.iter_mut().find(|a| a.number == mob.number) else {
            continue;
        };
        let looks = core::mem::take(&mut found.action.looks);
        found.action.looks = looks.name("color", color);
        if by_player.is_some() {
            found.action.answer = Some(ClickAnswer::Use);
            sound(ctx, world, mob)?;
        }
    }
    Ok(())
}

/// The dye's sound. The client of who dyes plays it itself.
fn sound(ctx: &mut Ctx, world: WorldHandle, mob: &MobSense) -> Result<(), Error> {
    let Some(click) = &mob.clicked else {
        return Ok(());
    };
    let player = ctx.player_by_uuid(Uuid(click.player))?.map(|p| p.handle);
    let at = Vec3::new(mob.feet.x, mob.feet.y, mob.feet.z);
    let sound = Sound::new("item.dye.use").category(SoundCategory::Player);
    hear_but(ctx, world, at, &sound, player)
}

#[cfg(test)]
mod tests {
    use super::mix;

    #[test]
    fn two_colours_mix_as_their_dyes_do_in_either_order() {
        assert_eq!(mix("red", "yellow"), Some("orange"));
        assert_eq!(mix("white", "black"), Some("gray"));
        assert_eq!(mix("red", "green"), None);
        assert_eq!(mix("red", "red"), None);
    }
}
