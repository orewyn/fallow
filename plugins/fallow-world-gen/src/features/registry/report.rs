//! `reports/blocks.json`, parsed once for every user of a data directory, and the block table
//! that is made from it.

use alloc::borrow::ToOwned as _;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::BlockRegistry;

use super::key::ABSENT;
use super::{BlockInfo, Property, Shape, State};
use crate::data::DataError;
use crate::fs::{Path, PathBuf};
use crate::math::java;

/// The report of each data directory, while somebody holds it.
static REPORTS: crate::shared::Shared<PathBuf, BlockRegistry> = crate::shared::Shared::new();

/// The block report of `vanilla_dir`: the registry of the instance's block states.
pub(crate) fn block_report(vanilla_dir: &Path) -> Result<Arc<BlockRegistry>, DataError> {
    REPORTS.get(&vanilla_dir.to_path_buf(), || {
        let path = vanilla_dir.join("reports/blocks.json");
        let text =
            crate::fs::read_to_string(&path).map_err(|cause| DataError::Read { path, cause })?;
        BlockRegistry::from_report(&text)
            .map_err(|e| DataError::invalid(alloc::format!("blocks.json: {e}")))
    })
}

/// The blocks of the report in the order of their names, and records the block and property
/// values of each state in `states`.
pub(super) fn read_blocks(
    report: &BlockRegistry,
    states: &mut [(u32, Vec<u8>)],
) -> Result<Vec<BlockInfo>, DataError> {
    let names = report.block_names();
    let mut ids: Vec<Vec<State>> = vec![Vec::new(); names.len()];
    for id in 0..report.state_count() {
        let id = u32::try_from(id).map_err(|_| DataError::invalid("state id"))?;
        if let Some(state) = report.state(id) {
            ids[state.block as usize].push(id);
        }
    }
    let mut order: Vec<usize> = (0..names.len()).collect();
    order.sort_by_key(|&block| &names[block]);
    order
        .into_iter()
        .enumerate()
        .map(|(index, block)| {
            let index = u32::try_from(index).map_err(|_| DataError::invalid("blocks"))?;
            Ok(read_block(
                report,
                &names[block],
                &ids[block],
                index,
                states,
            ))
        })
        .collect()
}

/// One block, from the IDs of its states. The report numbers the states in the order of the
/// property values, so the values of each property are in the order in which they appear.
fn read_block(
    report: &BlockRegistry,
    name: &str,
    of_block: &[State],
    index: u32,
    states: &mut [(u32, Vec<u8>)],
) -> BlockInfo {
    let each = || {
        of_block
            .iter()
            .filter_map(|&id| Some((id, report.state(id)?)))
    };
    let mut properties: Vec<(String, Vec<String>)> = Vec::new();
    for (_, state) in each() {
        for (at, (key, value)) in state.pairs().enumerate() {
            if at == properties.len() {
                properties.push((key.to_owned(), Vec::new()));
            }
            let all = &mut properties[at].1;
            if !all.iter().any(|known| known == value) {
                all.push(value.to_owned());
            }
        }
    }
    let total: usize = properties.iter().map(|p| p.1.len()).product();
    let mut ids = vec![0; total.max(1)];
    let mut default = 0;
    for (id, state) in each() {
        let mut values = Vec::with_capacity(properties.len());
        let mut radix = 0;
        for ((_, value), (_, all)) in state.pairs().zip(&properties) {
            let at = all.iter().position(|known| known == value).unwrap_or(0);
            radix = radix * all.len() + at;
            values.push(java::low_byte(at));
        }
        ids[radix] = id;
        if state.default {
            default = id;
        }
        if let Some(slot) = states.get_mut(id as usize) {
            *slot = (index, values);
        }
    }
    let positions = core::array::from_fn(|number| {
        let named = Property::NAMES[number];
        let at = properties.iter().position(|p| p.0 == named);
        at.map_or(ABSENT, java::low_byte)
    });
    BlockInfo {
        name: name.to_owned(),
        positions,
        class_bits: 0,
        shape: Shape::Still,
        properties,
        ids,
        default,
    }
}
