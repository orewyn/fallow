//! The calls of a [`Generators`] that are not chunks: the spawn point, the preset check, the
//! searches and the placing of structures.

use alloc::string::{String, ToString as _};
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::behaviour::Snapshot;
use orewyn::chunks::codec::{decode_chunks, encode_area, encode_built, encode_found, encode_spawn};
use orewyn::chunks::provider::{OldChunks, Sought, WorldGenerator as _};

use super::{DIMENSION_TYPES, Generators};

impl Generators {
    /// Has the generator of the world blend with the old chunks in `storage`.
    ///
    /// # Errors
    /// When `about` does not decode or has no vanilla dimension.
    pub fn use_storage(&mut self, about: &[u8], storage: Arc<dyn OldChunks>) -> Result<(), String> {
        let (world, made) = self.asked(about)?;
        made.use_storage(&world, storage);
        Ok(())
    }

    /// The dimension types, after a check that the preset of the world exists.
    ///
    /// # Errors
    /// Names the block, biome or structure set that the preset gets wrong.
    pub fn dimension_types(&mut self, about: &[u8]) -> Result<String, String> {
        let (world, made) = self.asked(about)?;
        made.dimension_types(&world)?;
        Ok(String::from(DIMENSION_TYPES))
    }

    /// The spawn point, as `encode_spawn` writes it.
    ///
    /// # Errors
    /// When `about` does not decode or has no vanilla dimension.
    pub fn spawn(&mut self, about: &[u8]) -> Result<Vec<u8>, String> {
        let (world, made) = self.asked(about)?;
        Ok(encode_spawn(made.spawn(&world)))
    }

    /// Whether new chunks of the world come with animals.
    ///
    /// # Errors
    /// When `about` does not decode or has no vanilla dimension.
    pub fn animals(&mut self, about: &[u8]) -> Result<bool, String> {
        let (world, made) = self.asked(about)?;
        Ok(made.animals(&world))
    }

    /// What `/locate` answers, as `encode_found` writes it.
    ///
    /// # Errors
    /// There is no such structure, biome or tag.
    pub fn find(
        &mut self,
        about: &[u8],
        biome: bool,
        sought: &str,
        from: [i32; 3],
    ) -> Result<Vec<u8>, String> {
        let (world, made) = self.asked(about)?;
        let sought = if biome {
            Sought::Biome(sought)
        } else {
            Sought::Structure(sought)
        };
        let found = made.find(&world, sought, from.into())?;
        Ok(encode_found(found.as_ref()))
    }

    /// The nearest start of `structure`, as `encode_spawn` writes it.
    ///
    /// # Errors
    /// There is no such structure.
    pub fn locate(
        &mut self,
        about: &[u8],
        structure: &str,
        from: [i32; 3],
        radius: i32,
    ) -> Result<Vec<u8>, String> {
        let (world, made) = self.asked(about)?;
        let at = made.locate_structure(&world, structure, from.into(), radius)?;
        Ok(encode_spawn(at))
    }

    /// The chunks that a start of `structure` at `at` covers, as `encode_area` writes them.
    ///
    /// # Errors
    /// There is no such structure.
    pub fn place_area(
        &mut self,
        about: &[u8],
        structure: &str,
        at: [i32; 3],
    ) -> Result<Vec<u8>, String> {
        let (world, made) = self.asked(about)?;
        Ok(encode_area(made.place_area(
            &world,
            structure,
            at.into(),
        )?))
    }

    /// That start over the chunks of `around`, as `encode_built` writes it.
    ///
    /// # Errors
    /// There is no such structure, or `around` does not decode.
    pub fn place(
        &mut self,
        about: &[u8],
        structure: &str,
        at: [i32; 3],
        around: &[u8],
    ) -> Result<Vec<u8>, String> {
        let chunks = decode_chunks(around).map_err(|e| e.to_string())?;
        let (world, made) = self.asked(about)?;
        let around = Snapshot::new(chunks.into_iter().map(Arc::new), &world.dimension);
        let built = made.place_copied(&world, structure, at.into(), &around)?;
        Ok(encode_built(built.as_ref()))
    }
}
