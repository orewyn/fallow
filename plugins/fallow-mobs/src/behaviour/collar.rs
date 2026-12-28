//! The collar of a tamed mob, which its owner dyes, as vanilla does.
//!
//! `ponytail:` it remembers the colour only while the plugin runs, so the first dye after a
//! restart is used up even if the collar already has its colour. Upgrade path: the mind is told
//! the looks of its mob.

use orewyn::chunks::mobs::MobSenses;

/// The dyes of vanilla, without `minecraft:` and `_dye`.
pub const DYES: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];

/// The colour of one collar.
#[derive(Debug, Default)]
pub(super) struct Collar(Option<&'static str>);

impl Collar {
    /// The new colour, when its owner clicked it with a dye of another one.
    pub(super) fn dye(&mut self, senses: &MobSenses<'_>) -> Option<&'static str> {
        let click = senses.clicked?;
        let owners = |p: &orewyn::chunks::mobs::MobPlayer| {
            p.id == click.player && senses.owner == Some(p.feet)
        };
        let dye = click
            .item
            .strip_prefix("minecraft:")?
            .strip_suffix("_dye")?;
        let color = DYES.into_iter().find(|&d| d == dye)?;
        if !senses.players.iter().any(owners) || self.0 == Some(color) {
            return None;
        }
        self.0 = Some(color);
        Some(color)
    }
}
