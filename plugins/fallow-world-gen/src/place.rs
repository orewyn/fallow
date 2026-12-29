//! What vanilla's `/place` puts into a running world. Each method of [`Generators`] here
//! copies the chunks it needs from a view of the world, places into the copy, and gives
//! the blocks, block entities and entities to write.
//!
//! The copy holds plains as its biome, and a structure is laid out on the terrain of the
//! default preset.

use alloc::string::{String, ToString as _};

use orewyn::chunks::Dimension;
use orewyn::chunks::behaviour::{BlockView, Built, JigsawStart};
use orewyn::chunks::provider::WorldCtx;
use orewyn::nbt::{self, Tag, gzip};

use crate::contract::Generators;
use crate::data::DataError;
use crate::features::{Library, library_of, placing};
use crate::structure::{Mirror, Rotation};

mod json;

/// The most bytes that a structure file may unpack to.
const MAX_UNPACKED: usize = 16 << 20;

/// What a placement did.
#[derive(Debug)]
pub enum Outcome {
    /// There is nothing of that name.
    Unknown,
    /// Nothing could be placed.
    Failed,
    /// A chunk that it needs is not loaded.
    Unloaded,
    /// What to write.
    Built(Built),
}

impl From<Option<Built>> for Outcome {
    fn from(built: Option<Built>) -> Self {
        match built {
            Some(built) if built.unloaded => Self::Unloaded,
            Some(built) if !built.blocks.is_empty() || !built.entities.is_empty() => {
                Self::Built(built)
            }
            _ => Self::Failed,
        }
    }
}

/// What `/place template` asks for.
#[derive(Clone, Copy, Debug)]
pub struct TemplateOrder<'a> {
    /// The template, with its namespace.
    pub template: &'a str,
    /// Where its origin goes.
    pub at: [i32; 3],
    /// How it is turned.
    pub rotation: Rotation,
    /// How it is mirrored, before the turn.
    pub mirror: Mirror,
    /// The share of blocks placed, from 0 to 1.
    pub integrity: f32,
    /// What the blocks left out and the variant are drawn with.
    pub seed: i64,
    /// Whether the blocks stay as saved, without taking the shapes of their neighbours.
    pub strict: bool,
}

impl Generators {
    /// The data of the dimension of `world`.
    fn data_of(
        &mut self,
        world: &WorldCtx,
    ) -> Result<(alloc::sync::Arc<Library>, Dimension), String> {
        let (dir, dimension) = self.generator(&world.dimension)?.data();
        let library = library_of(&dir).map_err(|e| e.to_string())?;
        Ok((library, dimension))
    }

    /// The configured feature `feature` at `at`, drawn with `seed`.
    ///
    /// # Errors
    /// When the data is missing or malformed.
    pub fn place_feature(
        &mut self,
        world: &WorldCtx,
        feature: &str,
        (at, seed): ([i32; 3], i64),
        view: &dyn BlockView,
    ) -> Result<Outcome, String> {
        let (library, extent) = self.data_of(world)?;
        placing::feature(&library, extent, view, feature, (at, seed)).map_err(|e| e.to_string())
    }

    /// A structure template: `file` is the gzipped NBT of a structure file, saved or of a
    /// data pack, else the template is the vanilla data's.
    ///
    /// # Errors
    /// When the data or the file is malformed.
    pub fn place_template(
        &mut self,
        world: &WorldCtx,
        order: &TemplateOrder<'_>,
        file: Option<&[u8]>,
        view: &dyn BlockView,
    ) -> Result<Outcome, String> {
        let (library, extent) = self.data_of(world)?;
        let json = match file {
            Some(file) => {
                let bytes = gzip::inflate(file, MAX_UNPACKED).map_err(|e| e.to_string())?;
                json::template(&Tag::Compound(
                    nbt::read(&bytes).map_err(|e| e.to_string())?,
                ))
            }
            None if order.template.starts_with("minecraft:") => {
                match library.data().structure(order.template) {
                    Err(DataError::Missing { .. }) => return Ok(Outcome::Unknown),
                    read => read.map_err(|e| e.to_string())?,
                }
            }
            None => return Ok(Outcome::Unknown),
        };
        placing::template(&library, extent, view, order, &json).map_err(|e| e.to_string())
    }

    /// What grows from a jigsaw pool.
    ///
    /// # Errors
    /// When the data is missing or malformed.
    pub fn place_jigsaw(
        &mut self,
        world: &WorldCtx,
        order: &JigsawStart<'_>,
        view: &dyn BlockView,
    ) -> Result<Outcome, String> {
        let made = self.generator(&world.dimension)?;
        Ok(made.jigsaw(world, order, view)?.into())
    }

    /// One start of `structure` in the chunk of `at`, whatever the biome there.
    ///
    /// # Errors
    /// When there is no such structure, or the data is missing or malformed.
    pub fn place_structure(
        &mut self,
        world: &WorldCtx,
        structure: &str,
        at: [i32; 3],
        view: &dyn BlockView,
    ) -> Result<Outcome, String> {
        let made = self.generator(&world.dimension)?;
        Ok(made.place(world, structure, at, view)?.into())
    }
}
