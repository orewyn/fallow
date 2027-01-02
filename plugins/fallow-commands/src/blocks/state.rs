//! The block that `/setblock` and `/fill` name.

use alloc::format;

use orewyn::prelude::*;

use super::namespaced;

/// The block that the command writes. A property that the command does not give keeps the
/// default of the block.
///
/// # Errors
///
/// When there is no such block, it does not take a property or a value, or it comes with
/// data, which is not taken yet. The words are vanilla's.
pub(super) fn state_of(ctx: &mut Ctx, block: &str) -> Result<BlockState, Error> {
    if block.contains('{') {
        return Err(Error::from(String::from("Block data is not supported yet")));
    }
    let (id, properties) = match block.split_once('[') {
        Some((id, rest)) => {
            let inside = rest
                .strip_suffix(']')
                .ok_or_else(|| Error::new("Expected closing ] for block state properties"))?;
            (namespaced(id), inside)
        }
        None => (namespaced(block), ""),
    };
    let mut state = ctx
        .block_state(&id)
        .map_err(|_| Error::from(format!("Unknown block type '{id}'")))?;
    // The name of the default state lists the properties of the block.
    let default = ctx.block_state_name(state)?;
    let mut seen = Vec::new();
    for property in properties.split(',').map(str::trim) {
        if property.is_empty() {
            continue;
        }
        let (name, value) = property.split_once('=').unwrap_or((property, ""));
        let (name, value) = (name.trim(), value.trim());
        let has = default
            .split(['[', ','])
            .skip(1)
            .any(|p| p.split_once('=').is_some_and(|(key, _)| key == name));
        if !has {
            return Err(Error::from(format!(
                "Block {id} does not have property '{name}'"
            )));
        }
        if seen.contains(&name) {
            return Err(Error::from(format!(
                "Property '{name}' can only be set once for block {id}"
            )));
        }
        seen.push(name);
        state = ctx.with_property(state, name, value).map_err(|_| {
            Error::from(format!(
                "Block {id} does not accept '{value}' for {name} property"
            ))
        })?;
    }
    Ok(state)
}
