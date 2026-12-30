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
/// Where the default components of every item are.
const ITEMS: &str = "reports/items";
/// Where the component types are listed.
const REGISTRIES: &str = "reports/registries.json";

fn bad(name: &str, why: &fallow_crafting::Error) -> Error {
    Error::from(alloc::format!("{name}: {why}"))
}

/// The members of the tag `tag`, with its `#`, of the items, as the data packs merged them.
fn item_tag(ctx: &mut Ctx, tag: &str) -> Result<Vec<String>, Error> {
    ctx.item_tag(tag.trim_start_matches('#'))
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

/// The cooking and smithing tables, read the first time a furnace or a smithing table asks
/// for them: reading every recipe file takes most of what a start would.
#[derive(Default)]
pub(super) struct Recipes(Option<(Smelting, Smithing)>);

impl Recipes {
    /// The tables. Data that does not read is said once, and leaves them empty.
    pub(super) fn get(&mut self, ctx: &mut Ctx) -> &mut (Smelting, Smithing) {
        self.0.get_or_insert_with(|| {
            recipes(ctx).unwrap_or_else(|why| {
                ctx.warn(why.message());
                Default::default()
            })
        })
    }
}

/// Every cooking and smithing recipe of the data, the item tags that they name, as the data
/// packs merged them, and the component types. It reads each recipe file once for both.
fn recipes(ctx: &mut Ctx) -> Result<(Smelting, Smithing), Error> {
    let mut smelting = Smelting::default();
    let mut smithing = Smithing::default();
    each_recipe(|name, file| {
        smelting.add(file).map_err(|e| bad(name, &e))?;
        smithing.add(name, file).map_err(|e| bad(name, &e))
    })?;
    while let Some(tag) = smelting.missing_tag().map(String::from) {
        smelting.set_tag(&tag, item_tag(ctx, &tag)?);
    }
    while let Some(tag) = smithing.missing_tag().map(String::from) {
        smithing.set_tag(&tag, item_tag(ctx, &tag)?);
    }
    let file = vanilla_data::read(REGISTRIES)?;
    smithing
        .add_components(&file)
        .map_err(|e| bad(REGISTRIES, &e))?;
    Ok((smelting, smithing))
}

/// Reads the tags that `table` names and does not have yet.
fn tags(ctx: &mut Ctx, table: &mut Enchanting) -> Result<(), Error> {
    while let Some((registry, tag)) = table.missing_tag() {
        let tag = String::from(tag);
        match registry {
            Registry::Block => {
                let members = ctx.block_tag(tag.trim_start_matches('#'))?;
                table.set_tag(registry, &tag, members);
            }
            Registry::Item => {
                let members = item_tag(ctx, &tag)?;
                table.set_tag(registry, &tag, members);
            }
            Registry::Enchantment => {
                let name = tag.trim_start_matches('#');
                let members = ctx.registry_tag(TagRegistry::Enchantment, name)?;
                table.set_tag(registry, &tag, members);
            }
        }
    }
    Ok(())
}

/// Every enchantment of the data, the tags that they and the table name and the component
/// types.
pub(super) fn enchantments(ctx: &mut Ctx) -> Result<Enchanting, Error> {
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
    tags(ctx, &mut table)?;
    let file = vanilla_data::read(REGISTRIES)?;
    table
        .add_components(&file)
        .map_err(|e| bad(REGISTRIES, &e))?;
    Ok(table)
}

/// Gives `add` the report of `item`; nothing for an item that vanilla does not have.
fn read_report(ctx: &mut Ctx, item: &str, add: impl FnOnce(Vec<u8>) -> Result<(), Error>) {
    let Some(name) = item.strip_prefix("minecraft:") else {
        return;
    };
    let file = vanilla_data::read(&alloc::format!("{ITEMS}/{name}.json"));
    if let Err(why) = file.and_then(add) {
        ctx.warn(why.message());
    }
}

/// Reads the report of `item` the first time it is on a table or an anvil.
pub(super) fn learn(ctx: &mut Ctx, table: &mut Enchanting, item: &str) {
    if table.has_item(item) {
        return;
    }
    let mut found = None;
    read_report(ctx, item, |file| {
        found = Some(file);
        Ok(())
    });
    let Some(file) = found else {
        return;
    };
    let added = table.add_item(item, &file).map_err(|e| bad(item, &e));
    if let Err(why) = added.and_then(|()| tags(ctx, table)) {
        ctx.warn(why.message());
    }
}

/// Reads the report of `item` the first time it is added at a smithing table.
pub(super) fn learn_material(ctx: &mut Ctx, table: &mut Smithing, item: &str) {
    if !table.has_item(item) {
        read_report(ctx, item, |file| {
            table.add_item(item, &file).map_err(|e| bad(item, &e))
        });
    }
}
