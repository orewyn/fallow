//! `/playsound` and `/stopsound`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

/// The slider that the command names, `master` when it names none.
fn category(name: &str) -> Option<SoundCategory> {
    use SoundCategory::{
        Ambient, Block, Hostile, Master, Music, Neutral, Player, Record, Ui, Voice, Weather,
    };
    [
        Master, Music, Record, Weather, Block, Hostile, Neutral, Player, Ambient, Voice, Ui,
    ]
    .into_iter()
    .find(|c| c.name() == name)
}

fn full_name(sound: &str) -> String {
    if sound.contains(':') {
        String::from(sound)
    } else {
        format!("minecraft:{sound}")
    }
}

/// A sound as the command takes it.
#[derive(Debug, Clone, Copy)]
pub struct PlayedSound<'a> {
    /// Its name, with or without `minecraft:`.
    pub sound: &'a str,
    /// The slider it is under; `master` when `None`.
    pub source: Option<&'a str>,
    /// From where it sounds.
    pub at: [f64; 3],
    /// Above 1 it carries farther.
    pub volume: f32,
    /// From 0 to 2.
    pub pitch: f32,
}

/// `/playsound` to the players `who`.
///
/// # Errors
///
/// When the sound or the volume is refused, or a player is gone.
pub fn play_to(
    ctx: &mut Ctx,
    who: &[PlayerHandle],
    played: PlayedSound<'_>,
) -> Result<Text, Error> {
    let name = full_name(played.sound);
    let slider = played.source.and_then(category).unwrap_or_default();
    let seed = ctx.tick().cast_signed();
    let sound = Sound::new(&name)
        .category(slider)
        .volume(played.volume)
        .pitch(played.pitch)
        .seed(seed);
    for &player in who {
        ctx.play_sound(player, &sound, played.at)?;
    }
    let to = match who {
        [one] => ctx.player_name(*one)?,
        many => format!("{} players", many.len()),
    };
    Ok(text!("Played sound {name} to {to}"))
}

/// `/stopsound` for the players `who`. A source of `*` or `None` means every slider.
///
/// # Errors
///
/// When there is no such slider, or a player is gone.
pub fn stop_for(
    ctx: &mut Ctx,
    who: &[PlayerHandle],
    source: Option<&str>,
    sound: Option<&str>,
) -> Result<Text, Error> {
    let slider = match source.filter(|s| *s != "*") {
        Some(source) => Some(
            category(source)
                .ok_or_else(|| Error::from(format!("Unknown sound source: {source}")))?,
        ),
        None => None,
    };
    let name = sound.map(full_name);
    for &player in who {
        ctx.stop_sound(player, name.as_deref(), slider)?;
    }
    Ok(match (slider.map(SoundCategory::name), name) {
        (Some(source), Some(name)) => text!("Stopped sound '{name}' on source '{source}'"),
        (Some(source), None) => text!("Stopped all '{source}' sounds"),
        (None, Some(name)) => text!("Stopped sound '{name}'"),
        (None, None) => text!("Stopped all sounds"),
    })
}
