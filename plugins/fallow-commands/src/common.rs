//! What several commands share.

use alloc::format;

use orewyn::prelude::*;

/// The colours of a team.
pub(crate) const COLORS: [&str; 16] = [
    "black",
    "dark_blue",
    "dark_green",
    "dark_aqua",
    "dark_red",
    "dark_purple",
    "gold",
    "gray",
    "dark_gray",
    "blue",
    "green",
    "aqua",
    "red",
    "light_purple",
    "yellow",
    "white",
];

/// What a command says and its number, which `execute store` reads.
#[derive(Debug, Clone, PartialEq)]
pub struct Said {
    /// The message.
    pub said: Text,
    /// The number.
    pub result: i32,
}

impl Said {
    /// A message whose number counts what it names.
    pub(crate) fn new(said: Text, count: usize) -> Self {
        let result = i32::try_from(count).unwrap_or(i32::MAX);
        Self { said, result }
    }
}

/// The ID in the namespace `minecraft` when it names none.
pub(crate) fn full_id(id: &str) -> String {
    if id.contains(':') {
        String::from(id)
    } else {
        format!("minecraft:{id}")
    }
}

/// Vanilla's refusal of a change that changes nothing.
pub(crate) fn unchanged(why: &str) -> Error {
    Error::from(format!("Nothing changed. {why}"))
}

/// Sets `field` to `to`, or fails as vanilla does when it is that already.
pub(crate) fn set_or_refuse<T: PartialEq>(field: &mut T, to: T, why: &str) -> Result<(), Error> {
    if *field == to {
        return Err(unchanged(why));
    }
    *field = to;
    Ok(())
}

/// How a message names `who`: one by name, more by their number.
pub(crate) fn named(ctx: &mut Ctx, who: &[PlayerHandle]) -> Result<String, Error> {
    match who {
        [one] => ctx.player_name(*one),
        many => Ok(format!("{} players", many.len())),
    }
}
