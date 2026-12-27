//! The words after the destination of `/clone`:
//! `[strict] [replace|masked|filtered <filter>] [force|move|normal]`.

use orewyn::prelude::*;

/// Which blocks of the source `/clone` copies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CloneFilter<'a> {
    /// Every block.
    #[default]
    All,
    /// Every block but air.
    Masked,
    /// The blocks that a block predicate takes, such as `#minecraft:logs`.
    Matching(&'a str),
}

/// What `/clone` does with the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CloneMode {
    /// Copies; the boxes may not overlap.
    #[default]
    Normal,
    /// Copies, also into the source itself.
    Force,
    /// Leaves air where the copied blocks were.
    Move,
}

impl CloneMode {
    fn parse(word: &str) -> Option<Self> {
        match word {
            "normal" => Some(Self::Normal),
            "force" => Some(Self::Force),
            "move" => Some(Self::Move),
            _ => None,
        }
    }
}

/// The words after the destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CloneOptions<'a> {
    /// Writes without telling the neighbours.
    pub strict: bool,
    /// Which blocks are copied.
    pub filter: CloneFilter<'a>,
    /// What happens to the source.
    pub mode: CloneMode,
}

/// The first word of `text` and what follows it.
fn split(text: &str) -> (&str, &str) {
    let (word, rest) = text.split_once(' ').unwrap_or((text, ""));
    (word, rest.trim_start())
}

impl<'a> CloneOptions<'a> {
    /// Reads the words after the destination.
    ///
    /// # Errors
    ///
    /// When a word is not one of `/clone`, or is out of its place.
    pub fn parse(text: &'a str) -> Result<Self, Error> {
        let mut options = Self::default();
        let mut rest = text.trim();
        if let ("strict", after) = split(rest) {
            options.strict = true;
            rest = after;
        }
        match split(rest) {
            ("replace", after) => rest = after,
            ("masked", after) => {
                options.filter = CloneFilter::Masked;
                rest = after;
            }
            ("filtered", after) => {
                // The filter may hold spaces, so the mode is read from the end.
                let (filter, last) = after.rsplit_once(' ').unwrap_or((after, ""));
                let mode = CloneMode::parse(last);
                let filter = if mode.is_some() { filter } else { after };
                options.filter = CloneFilter::Matching(filter.trim_end());
                options.mode = mode.unwrap_or_default();
                rest = if after.is_empty() { "filtered" } else { "" };
            }
            _ => {}
        }
        if !rest.is_empty() {
            options.mode = CloneMode::parse(rest)
                .ok_or_else(|| Error::new("Incorrect argument for command"))?;
        }
        Ok(options)
    }
}
