//! Every block and biome of a saved chunk, for comparing worlds.

use std::collections::BTreeMap;

use anyhow::{Context, Result, bail};
use fastnbt::Value;

use super::{World, field, list, unpack};

/// The block states of one section, and its biomes, cell by cell.
pub(crate) struct Section {
    pub(crate) blocks: Vec<String>,
    pub(crate) biomes: Vec<String>,
}

impl World<'_> {
    /// The sections of the chunk at `at` that hold blocks, by their heights.
    pub(crate) fn sections(&self, at: (i32, i32)) -> Result<BTreeMap<i64, Section>> {
        let chunk = self.chunk(at)?;
        let mut out = BTreeMap::new();
        for section in list(field(&chunk, "sections")?)? {
            let Ok(states) = field(section, "block_states") else {
                continue;
            };
            let height = field(section, "Y")?.as_i64().context("no height")?;
            let blocks = cells(states, 4096, 4, |state| self.defaults.text(state))?;
            let biomes = cells(field(section, "biomes")?, 64, 1, |biome| match biome {
                Value::String(name) => Ok(name.clone()),
                _ => bail!("a biome without a name"),
            })?;
            out.insert(height, Section { blocks, biomes });
        }
        Ok(out)
    }
}

/// The `count` cells of a paletted container whose indices take at least `least` bits.
fn cells(
    container: &Value,
    count: usize,
    least: u32,
    name: impl Fn(&Value) -> Result<String>,
) -> Result<Vec<String>> {
    let palette = list(field(container, "palette")?)?;
    let names = palette.iter().map(name).collect::<Result<Vec<_>>>()?;
    if let [only] = names.as_slice() {
        return Ok(vec![only.clone(); count]);
    }
    let Ok(Value::LongArray(data)) = field(container, "data") else {
        bail!("a container without its cells");
    };
    (0..count)
        .map(|cell| {
            let index = unpack(data, names.len(), least, cell)?;
            names.get(index).cloned().context("outside the palette")
        })
        .collect()
}
