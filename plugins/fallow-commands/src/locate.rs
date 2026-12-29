//! `/locate structure|biome|poi`, with vanilla's messages. A search answers in a later tick.

use alloc::format;

use orewyn::blocks::Nearest;
use orewyn::prelude::*;

use crate::common::full_id;

/// How far a structure is searched, in placement cells, as vanilla does.
const RADIUS: u32 = 100;

/// What `/locate` looks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sought {
    /// `locate structure`.
    Structure,
    /// `locate biome`.
    Biome,
    /// `locate poi`.
    Poi,
}

/// Vanilla's words for a kind that the instance does not know.
fn unknown_point(why: Error, name: &str) -> Error {
    if !why.message().starts_with("no point of interest") {
        return why;
    }
    let (kind, id) = name
        .strip_prefix('#')
        .map_or(("element", name), |tag| ("tag", tag));
    Error::from(format!(
        "Can't find {kind} '{id}' of type 'minecraft:point_of_interest_type'"
    ))
}

/// A search that was started, and what its answer repeats.
#[derive(Debug, Clone)]
pub struct Search {
    /// The ticket of the answer.
    pub ticket: Ticket,
    name: String,
    what: Sought,
    from: BlockPos,
}

impl Search {
    /// Starts to look for `name`, an ID or a tag with `#`, from `from` in the world
    /// `world`. The answer arrives at `#[orewyn::located]` for a structure, else at
    /// `#[orewyn::located_nearest]`.
    ///
    /// # Errors
    ///
    /// When the world cannot be searched, or 4 searches are open.
    pub fn start(
        ctx: &mut Ctx,
        world: &str,
        what: Sought,
        name: &str,
        at: Vec3,
    ) -> Result<Self, Error> {
        let block = |v: f64| {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "a world's border is within i32"
            )]
            let block = libm::floor(v) as i32;
            block
        };
        let from = BlockPos::new(block(at.x), block(at.y), block(at.z));
        let name = match name.strip_prefix('#') {
            Some(tag) => format!("#{}", full_id(tag)),
            None => full_id(name),
        };
        let handle = ctx.world(world)?;
        let ticket = match what {
            Sought::Structure => ctx.locate_structure(handle, &name, from, RADIUS)?,
            Sought::Biome => ctx.locate_biome(handle, &name, from)?,
            Sought::Poi => ctx
                .locate_point(handle, &name, from)
                .map_err(|why| unknown_point(why, &name))?,
        };
        Ok(Self {
            ticket,
            name,
            what,
            from,
        })
    }

    /// What the answer of a structure search says.
    #[must_use]
    pub fn structure(&self, found: Option<BlockPos>) -> Text {
        match found {
            Some(at) => self.found(&self.name, at),
            None => self.nothing(),
        }
    }

    /// What the answer of a biome or point search says.
    #[must_use]
    pub fn nearest(&self, found: Option<&Nearest>) -> Text {
        match found {
            Some(found) if self.name.starts_with('#') => {
                self.found(&format!("{} ({})", self.name, found.id), found.at)
            }
            Some(found) => self.found(&self.name, found.at),
            None => self.nothing(),
        }
    }

    /// Where it is, with the position to click as vanilla has it.
    fn found(&self, name: &str, at: BlockPos) -> Text {
        let gap = |to: i32, from: i32| {
            let gap = f64::from(to) - f64::from(from);
            gap * gap
        };
        let flat = gap(at.x, self.from.x) + gap(at.z, self.from.z);
        // Only a biome is found at a height: vanilla shows `~` for the others.
        let (height, squared) = if self.what == Sought::Biome {
            (format!("{}", at.y), flat + gap(at.y, self.from.y))
        } else {
            (String::from("~"), flat)
        };
        let position = Text::plain(format!("[{}, {height}, {}]", at.x, at.z))
            .color("green")
            .suggest_command(format!("/tp @s {} {height} {}", at.x, at.z))
            .hover(Text::translate("chat.coordinates.tooltip", []));
        let away = libm::floor(libm::sqrt(squared));
        Text::plain(format!("The nearest {name} is at "))
            .then(position)
            .then(Text::plain(format!(" ({away} blocks away)")))
    }

    fn nothing(&self) -> Text {
        let name = &self.name;
        Text::plain(match self.what {
            Sought::Structure => {
                format!("Could not find a structure of type \"{name}\" nearby")
            }
            Sought::Biome => {
                format!("Could not find a biome of type \"{name}\" within a reasonable distance")
            }
            Sought::Poi => format!(
                "Could not find a point of interest of type \"{name}\" within a reasonable distance"
            ),
        })
    }
}
