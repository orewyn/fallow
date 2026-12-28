//! The slot names of vanilla, and the number of each slot.

use alloc::format;

use orewyn::prelude::*;

/// How the items of a command go over the slots that it names, at each target anew.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemSpread {
    /// `replace`: each item once, and the slots that are left keep what they hold.
    Replace,
    /// `fill`: the items again and again, until every slot has one.
    Fill,
    /// `override`: each item once, and the slots that are left are emptied.
    Override,
}

impl ItemSpread {
    /// What each of the `slots` gets. `items` has at least one, which can be empty.
    pub(super) fn over(
        self,
        slots: impl Iterator<Item = u16>,
        items: &[Option<Item>],
    ) -> Vec<(u16, Option<Item>)> {
        let items = items.iter().cloned();
        match self {
            Self::Replace => slots.zip(items).collect(),
            Self::Fill => slots.zip(items.cycle()).collect(),
            Self::Override => slots.zip(items.chain(core::iter::repeat(None))).collect(),
        }
    }
}

/// The number of the slot that a mob or a player holds in the main hand.
pub(crate) const MAIN_HAND: u16 = 98;
/// The off hand.
pub(crate) const OFF_HAND: u16 = 99;
/// The boots; the leggings, chestplate and helmet follow.
pub(super) const FEET: u16 = 100;
/// The helmet.
pub(super) const HEAD: u16 = 103;
const BODY: u16 = 105;

/// The names of one slot.
const SINGLE: [(&str, u16); 12] = [
    ("contents", 0),
    ("weapon", MAIN_HAND),
    ("weapon.mainhand", MAIN_HAND),
    ("weapon.offhand", OFF_HAND),
    ("armor.head", HEAD),
    ("armor.chest", 102),
    ("armor.legs", 101),
    ("armor.feet", FEET),
    ("armor.body", BODY),
    ("saddle", 106),
    ("horse.chest", 499),
    ("player.cursor", 499),
];

/// The names that end in a number: what comes before it, the number of slot 0 and how many
/// there are.
const RANGES: [(&str, u16, u16); 7] = [
    ("container.", 0, 54),
    ("hotbar.", 0, 9),
    ("inventory.", 9, 27),
    ("enderchest.", 200, 27),
    ("mob.inventory.", 300, 8),
    ("horse.", 500, 15),
    ("player.crafting.", 500, 4),
];

/// The slots that `name` means, such as one for `hotbar.0` and nine for `hotbar.*`.
///
/// # Errors
///
/// When vanilla has no slot of this name.
pub(crate) fn parse(name: &str) -> Result<Vec<u16>, Error> {
    if let Some(&(_, slot)) = SINGLE.iter().find(|s| s.0 == name) {
        return Ok(Vec::from([slot]));
    }
    match name {
        "weapon.*" => return Ok(Vec::from([MAIN_HAND, OFF_HAND])),
        "armor.*" => return Ok((FEET..=HEAD).chain([BODY]).collect()),
        _ => {}
    }
    let found = RANGES.iter().find_map(|&(before, first, many)| {
        let number = name.strip_prefix(before)?;
        if number == "*" {
            return Some((first..first + many).collect());
        }
        let number: u16 = number.parse().ok().filter(|&n| n < many)?;
        Some(Vec::from([first + number]))
    });
    found.ok_or_else(|| Error::from(format!("Unknown slot '{name}'")))
}
