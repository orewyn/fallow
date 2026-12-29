//! Vanilla's advancements, read from the extracted data and added under their vanilla names.
//! Orewyn awards them and gives their rewards.

use alloc::format;

use orewyn::prelude::*;
use orewyn::{data_packs, vanilla_data};
use serde_json::{Value, json};

/// Where vanilla's advancements are, in its data and in a data pack.
const FOLDER: &str = "data/minecraft/advancement/";

/// Adds each of vanilla's advancements that `keep` wants, and returns how many it added.
/// `keep` gets the name without `minecraft:`, such as `story/mine_stone`. An advancement
/// whose parent is not added does not show, so keep the parents of what you keep.
///
/// Call it in a reaction to `orewyn:advancement/load`, with `"vanilla:advancements" = false`
/// in `[plugins]`. It needs the permissions `host:advancements/write`,
/// `host:vanilla-data/read`, `host:data-packs/read` and `host:log/write`.
///
/// One that a data pack gives is left to the pack. One with a condition that Orewyn cannot
/// check shows and is never earned, as with Orewyn's own advancements. Any other that
/// Orewyn refuses is logged and left out.
///
/// # Errors
///
/// When the data cannot be read, or Orewyn refuses the first advancement, as it does while
/// its own are on.
pub fn add_vanilla(ctx: &mut Ctx, mut keep: impl FnMut(&str) -> bool) -> Result<u32, Error> {
    let mut added = 0;
    let mut folders: Vec<String> = Vec::from([String::new()]);
    while let Some(folder) = folders.pop() {
        for entry in vanilla_data::list(&format!("{FOLDER}{folder}"))? {
            let path = format!("{folder}{entry}");
            if entry.ends_with('/') {
                folders.push(path);
                continue;
            }
            let Some(name) = path.strip_suffix(".json") else {
                continue;
            };
            // `ponytail:` a plugin does not see the filter of a data pack, so what a filter
            // takes away is added. Upgrade path: Orewyn tells which names a filter hides.
            if !keep(name) || data_packs::count(&format!("{FOLDER}{path}"))? > 0 {
                continue;
            }
            match add(ctx, name, &path) {
                Ok(()) => added += 1,
                // Every other one would be refused for the same reason.
                Err(why) if added == 0 => return Err(why),
                Err(why) => ctx.warn(why.message()),
            }
        }
    }
    Ok(added)
}

/// Adds the advancement `name`, of the file `path`.
fn add(ctx: &mut Ctx, name: &str, path: &str) -> Result<(), Error> {
    let file = vanilla_data::read(&format!("{FOLDER}{path}"))?;
    let json = String::from_utf8(file).map_err(|e| Error::from(format!("{path}: {e}")))?;
    let id = format!("minecraft:{name}");
    let Err(why) = ctx.add_advancement(&id, &json) else {
        return Ok(());
    };
    // Orewyn refuses such a condition of a plugin, and never earns it in its own tree. Left
    // out, it would take its children with it.
    if !why.message().contains("cannot check") {
        return Err(why);
    }
    ctx.add_advancement(&id, &never_earned(&json).ok_or(why)?)
}

/// `json` with every criterion impossible. The names stay, so saved progress stays.
fn never_earned(json: &str) -> Option<String> {
    let mut advancement: Value = serde_json::from_str(json).ok()?;
    for criterion in advancement
        .get_mut("criteria")?
        .as_object_mut()?
        .values_mut()
    {
        *criterion = json!({"trigger": "minecraft:impossible"});
    }
    Some(advancement.to_string())
}

#[cfg(test)]
mod tests {
    use super::never_earned;

    #[test]
    fn a_refused_advancement_keeps_its_names_and_is_never_earned() {
        let json = r#"{"parent":"minecraft:adventure/root","criteria":{"exile":{"trigger":"minecraft:x","conditions":{}}}}"#;
        let expected = r#"{"parent":"minecraft:adventure/root","criteria":{"exile":{"trigger":"minecraft:impossible"}}}"#;
        assert_eq!(never_earned(json).as_deref(), Some(expected));
    }
}
