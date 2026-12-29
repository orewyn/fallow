//! The block states and container items of a saved dimension, read from its region files.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use fastnbt::Value;

pub(crate) use sections::Section;

mod sections;

/// The properties of each block's default state, which a saved state leaves out.
pub(crate) struct Defaults(BTreeMap<String, BTreeMap<String, String>>);

impl Defaults {
    /// Reads the block report that Mojang's data generator wrote into the checkout `sdk`.
    pub(crate) fn read(sdk: &Path, version: &str) -> Result<Self> {
        let report = sdk.join(format!("data/vanilla/{version}/reports/blocks.json"));
        let text = fs::read(&report).with_context(|| format!("reading {}", report.display()))?;
        let blocks: serde_json::Map<String, serde_json::Value> = serde_json::from_slice(&text)?;
        let defaults = blocks.into_iter().map(|(name, block)| {
            let states = block["states"].as_array();
            let default = states.into_iter().flatten().find(|s| s["default"] == true);
            let properties = default.and_then(|s| s["properties"].as_object());
            let properties = properties
                .into_iter()
                .flatten()
                .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
                .collect();
            (name, properties)
        });
        Ok(Self(defaults.collect()))
    }

    /// A palette entry as `name[key=value,...]` with every property, in the order of the keys.
    /// An entry is a bare name, or `id` and `properties`; a list that mixes both wraps each
    /// bare name in a compound under the empty key.
    fn text(&self, state: &Value) -> Result<String> {
        let name = match state {
            Value::String(_) => state,
            // Pumpkin still writes `Name` and `Properties`, the keys before 26.4.
            _ => field(state, "id")
                .or_else(|_| field(state, ""))
                .or_else(|_| field(state, "Name"))?,
        };
        let Value::String(name) = name else {
            anyhow::bail!("a block without a name");
        };
        let mut properties = self.0.get(name).context("an unknown block")?.clone();
        let saved = field(state, "properties").or_else(|_| field(state, "Properties"));
        if let Ok(Value::Compound(saved)) = saved {
            for (key, value) in saved {
                if let Value::String(value) = value {
                    properties.insert(key.clone(), value.clone());
                }
            }
        }
        if properties.is_empty() {
            return Ok(name.clone());
        }
        let properties: Vec<String> = properties
            .into_iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        Ok(format!("{name}[{}]", properties.join(",")))
    }
}

/// The chunks of a saved world, each read once.
pub(crate) struct World<'a> {
    defaults: &'a Defaults,
    regions: PathBuf,
    chunks: BTreeMap<(i32, i32), Value>,
}

impl<'a> World<'a> {
    /// The overworld of a world folder.
    pub(crate) fn new(folder: &Path, defaults: &'a Defaults) -> Self {
        Self::of(folder, "minecraft:overworld", defaults)
    }

    /// The dimension `id` of a world folder.
    pub(crate) fn of(folder: &Path, id: &str, defaults: &'a Defaults) -> Self {
        let dimension = id.replace(':', "/");
        Self {
            defaults,
            regions: folder.join(format!("dimensions/{dimension}/region")),
            chunks: BTreeMap::new(),
        }
    }

    /// The state at a position, as `name[key=value,...]` with the keys in order.
    pub(super) fn state(&mut self, [x, y, z]: [i32; 3]) -> Result<String> {
        let at = (x.div_euclid(16), z.div_euclid(16));
        if !self.chunks.contains_key(&at) {
            let chunk = self.chunk(at)?;
            self.chunks.insert(at, chunk);
        }
        let sections = list(field(&self.chunks[&at], "sections")?)?;
        let height = y.div_euclid(16);
        let section = sections
            .iter()
            .find(|s| field(s, "Y").is_ok_and(|v| v.as_i64() == Some(height.into())))
            .with_context(|| format!("no section at height {y}"))?;
        let states = field(section, "block_states")?;
        let palette = list(field(states, "palette")?)?;
        let cell = (y.rem_euclid(16) * 256 + z.rem_euclid(16) * 16 + x.rem_euclid(16))
            .unsigned_abs() as usize;
        let index = if palette.len() == 1 {
            0
        } else {
            let Ok(Value::LongArray(data)) = field(states, "data") else {
                anyhow::bail!("a section without its blocks");
            };
            unpack(data, palette.len(), 4, cell)?
        };
        self.defaults
            .text(palette.get(index).context("a block outside the palette")?)
    }

    /// What the container at a position holds: slot, item and count, by slot.
    pub(super) fn items(&mut self, [x, y, z]: [i32; 3]) -> Result<Vec<(i64, String, i64)>> {
        let at = (x.div_euclid(16), z.div_euclid(16));
        if !self.chunks.contains_key(&at) {
            let chunk = self.chunk(at)?;
            self.chunks.insert(at, chunk);
        }
        let entities = list(field(&self.chunks[&at], "block_entities")?)?;
        let here = |e: &&Value| {
            let at = |key| field(e, key).ok().and_then(Value::as_i64);
            [at("x"), at("y"), at("z")] == [x, y, z].map(|v| Some(v.into()))
        };
        let entity = entities.iter().find(here);
        let entity = entity.with_context(|| format!("no container at {x} {y} {z}"))?;
        // A container that holds nothing may save no list.
        let Ok(saved) = field(entity, "Items") else {
            return Ok(Vec::new());
        };
        let mut items = Vec::new();
        for item in list(saved)? {
            let number = |key| field(item, key).ok().and_then(Value::as_i64);
            let Value::String(name) = field(item, "id")? else {
                anyhow::bail!("an item without a name");
            };
            let slot = number("Slot").context("an item without a slot")?;
            items.push((slot, name.clone(), number("count").unwrap_or(1)));
        }
        items.sort();
        Ok(items)
    }

    fn chunk(&self, (x, z): (i32, i32)) -> Result<Value> {
        let path = self
            .regions
            .join(format!("r.{}.{}.mca", x.div_euclid(32), z.div_euclid(32)));
        let file = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        let entry = (x.rem_euclid(32) + z.rem_euclid(32) * 32).unsigned_abs() as usize * 4;
        let header = file.get(entry..entry + 4).context("a short region file")?;
        let sector = u32::from_be_bytes([0, header[0], header[1], header[2]]) as usize;
        ensure!(sector > 0, "chunk {x} {z} was not saved");
        let start = sector * 4096;
        let header = file.get(start..start + 5).context("a short region file")?;
        let length = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as usize;
        ensure!(header[4] == 2, "a chunk that is not compressed with zlib");
        let body = file
            .get(start + 5..start + 4 + length)
            .context("a short chunk")?;
        let mut nbt = Vec::new();
        flate2::read::ZlibDecoder::new(body).read_to_end(&mut nbt)?;
        Ok(fastnbt::from_bytes(&nbt)?)
    }
}

/// The palette index of a cell: the fewest bits that hold the palette, at least four, and no
/// index across two longs.
fn unpack(data: &[i64], palette: usize, least: u32, cell: usize) -> Result<usize> {
    let bits = (usize::BITS - (palette - 1).leading_zeros()).max(least) as usize;
    let per_long = 64 / bits;
    let long = data.get(cell / per_long).context("a short section")?;
    let value = (long.cast_unsigned() >> (cell % per_long * bits)) & ((1 << bits) - 1);
    Ok(usize::try_from(value)?)
}

fn field<'a>(value: &'a Value, key: &str) -> Result<&'a Value> {
    let Value::Compound(map) = value else {
        anyhow::bail!("no compound around {key}");
    };
    map.get(key).with_context(|| format!("no {key}"))
}

fn list(value: &Value) -> Result<&[Value]> {
    match value {
        Value::List(list) => Ok(list),
        _ => anyhow::bail!("not a list"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_index_never_crosses_two_longs() {
        // Seventeen states take five bits, twelve to a long.
        let data = [0, 7_i64 << 5];
        assert_eq!(unpack(&data, 17, 4, 13).ok(), Some(7));
    }
}
