//! What assembly reads of a structure template, in the JSON that `extract-data` writes
//! (ADR 0211): `size`, `palette` or `palettes`, and `blocks` with `pos`, `state` and `nbt`.

use crate::fs::Path;
use crate::math::java;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use serde::Deserialize;
use serde_json::Value;

use super::geom::{Direction, Pos};
use super::json::full_id;
use crate::data::{DataError, vanilla_name};

/// One jigsaw block of a template, in template coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Jigsaw {
    /// The position.
    pub pos: Pos,
    /// The face it connects with.
    pub front: Direction,
    /// Its top, which an aligned joint matches.
    pub top: Direction,
    /// Whether the joint may turn.
    pub rollable: bool,
    /// The name others target; `None` accepts any.
    pub name: Option<Arc<str>>,
    /// The pool it draws from.
    pub pool: Arc<str>,
    /// The name it looks for.
    pub target: Arc<str>,
    /// The order in which its child is expanded.
    pub placement_priority: i32,
    /// The order in which it is tried.
    pub selection_priority: i32,
}

/// What assembly needs of a template.
#[derive(Clone, Debug, Default)]
pub struct Template {
    /// Width, height and depth.
    pub size: Pos,
    /// The jigsaw blocks, ordered by y, x, z.
    pub jigsaws: Vec<Jigsaw>,
}

/// What is read of a converted template. A struct and not a `Value` tree: a template has
/// thousands of blocks, and only its jigsaws are kept.
#[derive(Deserialize)]
struct File {
    size: [i32; 3],
    palette: Option<Vec<Entry>>,
    palettes: Option<Vec<Vec<Entry>>>,
    blocks: Vec<Block>,
}

/// A palette entry, in either spelling that templates use.
#[derive(Deserialize)]
struct Entry {
    #[serde(rename = "Name")]
    old_name: Option<String>,
    id: Option<String>,
    #[serde(rename = "Properties")]
    old_properties: Option<Properties>,
    properties: Option<Properties>,
}

#[derive(Deserialize)]
struct Properties {
    orientation: Option<String>,
}

#[derive(Deserialize)]
struct Block {
    state: i32,
    pos: Option<[i32; 3]>,
    #[serde(default)]
    nbt: Value,
}

/// `nbt` is the block's data as typed JSON.
fn jigsaw(pos: Pos, state: &Entry, nbt: &Value) -> Option<Jigsaw> {
    let nbt = &nbt["compound"];
    let properties = state.old_properties.as_ref().or(state.properties.as_ref());
    let orientation = properties?.orientation.as_deref()?;
    let (front, top) = orientation.split_once('_')?;
    let (front, top) = (Direction::parse(front)?, Direction::parse(top)?);
    let id =
        |key: &str| -> Arc<str> { full_id(nbt[key]["string"].as_str().unwrap_or("empty")).into() };
    Some(Jigsaw {
        pos,
        front,
        top,
        rollable: match nbt["joint"]["string"].as_str() {
            Some(joint) => joint == "rollable",
            None => !front.is_horizontal(),
        },
        name: Some(id("name")),
        pool: id("pool"),
        target: id("target"),
        placement_priority: java::l2i(nbt["placement_priority"]["int"].as_i64().unwrap_or(0)),
        selection_priority: java::l2i(nbt["selection_priority"]["int"].as_i64().unwrap_or(0)),
    })
}

impl Template {
    /// Reads the size and jigsaws of a converted template.
    ///
    /// # Errors
    /// When the file is malformed.
    pub fn load(root: &Path, id: &str) -> Result<Self, DataError> {
        let Some(name) = vanilla_name(id) else {
            return Ok(Self::default());
        };
        let file = root.join(format!("structure/{name}.json"));
        // Vanilla's own pools name a few templates that the jar lacks; it places nothing
        // for them (`getOrEmpty`).
        if !file.exists() {
            return Ok(Self::default());
        }
        let text = crate::fs::read_to_string(&file).map_err(|cause| DataError::Read {
            path: file.clone(),
            cause,
        })?;
        let template = serde_json::from_str(&text)
            .map_err(|source| DataError::Parse { path: file, source })?;
        Self::of(template, id)
    }

    /// Reads the size and jigsaws of the JSON of the template `id`.
    ///
    /// # Errors
    /// When it is malformed.
    pub fn parse(json: &Value, id: &str) -> Result<Self, DataError> {
        Self::of(File::deserialize(json).map_err(|_| malformed(id))?, id)
    }

    fn of(file: File, id: &str) -> Result<Self, DataError> {
        let bad = || malformed(id);
        let palette = file
            .palette
            .or_else(|| file.palettes?.into_iter().next())
            .ok_or_else(bad)?;
        let mut jigsaws = Vec::new();
        for block in &file.blocks {
            let state = usize::try_from(block.state)
                .ok()
                .and_then(|i| palette.get(i))
                .ok_or_else(bad)?;
            if state
                .old_name
                .as_ref()
                .or(state.id.as_ref())
                .map(String::as_str)
                != Some("minecraft:jigsaw")
            {
                continue;
            }
            let pos = block.pos.ok_or_else(bad)?;
            jigsaws.push(jigsaw(pos, state, &block.nbt).ok_or_else(bad)?);
        }
        jigsaws.sort_by_key(|j| (j.pos[1], j.pos[0], j.pos[2]));
        Ok(Self {
            size: file.size,
            jigsaws,
        })
    }
}

fn malformed(id: &str) -> DataError {
    DataError::invalid(format!("template {id}: malformed"))
}
