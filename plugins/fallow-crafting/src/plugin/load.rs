//! What the plugin reads of the extracted data.

use fallow_crafting::{Brewing, Enchanting, Registry, Smelting, Smithing};
use orewyn::prelude::*;
use orewyn::vanilla_data;

/// Where vanilla's brewing recipes are.
const BREWING: &str = "data/minecraft/recipe/brewing";
/// Where every other recipe is.
const RECIPES: &str = "data/minecraft/recipe";
/// Where the enchantments are.
const ENCHANTMENTS: &str = "data/minecraft/enchantment";
/// Where every tag is, by registry.
const TAGS: &str = "data/minecraft/tags";
/// Where the default components of every item are.
const ITEMS: &str = "reports/items";
/// Where the component types are listed.
const REGISTRIES: &str = "reports/registries.json";

fn bad(name: &str, why: &fallow_crafting::Error) -> Error {
    Error::from(alloc::format!("{name}: {why}"))
}

/// The file of the tag `tag`, with its `#`, of `registry`.
fn tag_file(registry: &str, tag: &str) -> Result<Vec<u8>, Error> {
    let name = tag.trim_start_matches("#minecraft:");
    vanilla_data::read(&alloc::format!("{TAGS}/{registry}/{name}.json"))
}

/// Every recipe file of the data, but those of brewing, which have a folder of their own.
fn each_recipe(mut add: impl FnMut(&str, &[u8]) -> Result<(), Error>) -> Result<(), Error> {
    for name in vanilla_data::list(RECIPES)? {
        if !name.ends_with('/') {
            let file = vanilla_data::read(&alloc::format!("{RECIPES}/{name}"))?;
            add(&name, &file)?;
        }
    }
    Ok(())
}

/// Every brewing recipe of the data.
pub(super) fn brewing() -> Result<Brewing, Error> {
    let mut brewing = Brewing::default();
    for name in vanilla_data::list(BREWING)? {
        let file = vanilla_data::read(&alloc::format!("{BREWING}/{name}"))?;
        brewing.add(&file).map_err(|e| bad(&name, &e))?;
    }
    Ok(brewing)
}

/// Every cooking recipe of the data, and the item tags that they name.
pub(super) fn cooking() -> Result<Smelting, Error> {
    let mut smelting = Smelting::default();
    each_recipe(|name, file| smelting.add(file).map_err(|e| bad(name, &e)))?;
    while let Some(tag) = smelting.missing_tag().map(String::from) {
        let file = tag_file("item", &tag)?;
        smelting.add_tag(&tag, &file).map_err(|e| bad(&tag, &e))?;
    }
    Ok(smelting)
}

/// Every smithing recipe of the data, the item tags that they name and the component types.
pub(super) fn smithing() -> Result<Smithing, Error> {
    let mut table = Smithing::default();
    each_recipe(|name, file| table.add(name, file).map_err(|e| bad(name, &e)))?;
    while let Some(tag) = table.missing_tag().map(String::from) {
        let file = tag_file("item", &tag)?;
        table.add_tag(&tag, &file).map_err(|e| bad(&tag, &e))?;
    }
    let file = vanilla_data::read(REGISTRIES)?;
    table
        .add_components(&file)
        .map_err(|e| bad(REGISTRIES, &e))?;
    Ok(table)
}

/// Reads the tags that `table` names and does not have yet.
fn tags(table: &mut Enchanting) -> Result<(), Error> {
    while let Some((registry, tag)) = table.missing_tag() {
        let tag = String::from(tag);
        let folder = match registry {
            Registry::Block => "block",
            Registry::Enchantment => "enchantment",
            Registry::Item => "item",
        };
        let file = tag_file(folder, &tag)?;
        table
            .add_tag(registry, &tag, &file)
            .map_err(|e| bad(&tag, &e))?;
    }
    Ok(())
}

/// Every enchantment of the data, the tags that they and the table name and the component
/// types.
pub(super) fn enchantments() -> Result<Enchanting, Error> {
    let mut table = Enchanting::default();
    for name in vanilla_data::list(ENCHANTMENTS)? {
        if let Some(short) = name.strip_suffix(".json") {
            let file = vanilla_data::read(&alloc::format!("{ENCHANTMENTS}/{name}"))?;
            let id = alloc::format!("minecraft:{short}");
            table
                .add_enchantment(&id, &file)
                .map_err(|e| bad(&name, &e))?;
        }
    }
    tags(&mut table)?;
    let file = vanilla_data::read(REGISTRIES)?;
    table
        .add_components(&file)
        .map_err(|e| bad(REGISTRIES, &e))?;
    Ok(table)
}

/// The report of `item`; `None` for an item that vanilla does not have.
fn report(item: &str) -> Option<Result<Vec<u8>, Error>> {
    let name = item.strip_prefix("minecraft:")?;
    let path = alloc::format!("{ITEMS}/{name}.json");
    Some(vanilla_data::read(&path))
}

/// Reads the report of `item` the first time it is on a table or an anvil.
pub(super) fn learn(ctx: &mut Ctx, table: &mut Enchanting, item: &str) {
    if table.has_item(item) {
        return;
    }
    let Some(file) = report(item) else {
        return;
    };
    let added = file.and_then(|file| {
        table.add_item(item, &file).map_err(|e| bad(item, &e))?;
        tags(table)
    });
    if let Err(why) = added {
        ctx.warn(why.message());
    }
}

/// Reads the report of `item` the first time it is added at a smithing table.
pub(super) fn learn_material(ctx: &mut Ctx, table: &mut Smithing, item: &str) {
    if table.has_item(item) {
        return;
    }
    let Some(file) = report(item) else {
        return;
    };
    let added = file.and_then(|file| table.add_item(item, &file).map_err(|e| bad(item, &e)));
    if let Err(why) = added {
        ctx.warn(why.message());
    }
}
