//! `/place`, with vanilla's messages. `fallow-world-gen` places into a copy of the chunks,
//! and the copy is then written to the world.

use alloc::format;
use core::cell::RefCell;

use fallow_world_gen::contract::Generators;
use fallow_world_gen::place::{Outcome, TemplateOrder};
use orewyn::blocks::BlockEntity;
use orewyn::chunks::behaviour::{BlockView, Built, JigsawStart};
use orewyn::chunks::provider::WorldCtx;
use orewyn::chunks::{Compound, Tag};
use orewyn::prelude::*;
use orewyn::schematic::Entity;
use orewyn::{data_packs, structures};

use crate::blocks::namespaced;
use crate::loaded::not_loaded;
use orewyn::nbt;

/// What `/place` puts into the world.
#[derive(Debug, Clone, Copy)]
pub enum Placing<'a> {
    /// A configured feature.
    Feature(&'a str),
    /// What grows from a template pool.
    Jigsaw {
        /// The template pool.
        pool: &'a str,
        /// The name of the jigsaw of the first piece that goes at the position.
        target: &'a str,
        /// The most pieces deep.
        depth: i32,
    },
    /// One start of a structure.
    Structure(&'a str),
    /// A structure template. Its `template` and `at` count, and a seed of 0 draws one.
    Template(TemplateOrder<'a>),
}

/// What the placement reads of the running world.
struct Seen<'a> {
    ctx: RefCell<&'a mut Ctx>,
    world: WorldHandle,
}

impl BlockView for Seen<'_> {
    fn state(&self, pos: [i32; 3]) -> Option<u32> {
        // A read that fails counts as a chunk that is not loaded.
        let state = self.ctx.borrow_mut().block(self.world, pos).ok()?;
        state.map(|state| state.0)
    }
}

/// What a placement did, and vanilla's answers to it: there is nothing of that name, nothing
/// was placed, and success.
type Done = (Outcome, String, &'static str, String);

/// Places `what` at `at` in the world `name`, and gives vanilla's answer. `generators`
/// keeps the data that it reads, for the next call.
///
/// # Errors
///
/// Vanilla's answer when there is nothing of that name, nothing could be placed or a
/// chunk is not loaded. Also when the data or the world cannot be read or written.
pub fn place(
    ctx: &mut Ctx,
    generators: &mut Generators,
    name: &str,
    at: [i32; 3],
    what: Placing<'_>,
) -> Result<String, Error> {
    let handle = ctx.world(name)?;
    let world = WorldCtx {
        world: name.into(),
        seed: ctx.seed(handle)?,
        // As vanilla, a world without structures can have one placed.
        structures: true,
        dimension: ctx.dimension(handle)?,
        preset: orewyn::chunks::preset::Preset::Normal,
    };
    let seed = ctx.random(0).next_u64().cast_signed();
    let [x, y, z] = at;
    let here = format!("{x}, {y}, {z}");
    let (outcome, unknown, failed, said) = match what {
        Placing::Feature(feature) => {
            let id = namespaced(feature);
            let view = seen(ctx, handle);
            (
                generators.place_feature(&world, &id, (at, seed), &view)?,
                format!("There is no feature with type \"{id}\""),
                "Failed to place feature",
                format!("Placed \"{id}\" at {here}"),
            )
        }
        Placing::Jigsaw {
            pool,
            target,
            depth,
        } => {
            let (pool, target) = (namespaced(pool), namespaced(target));
            let order = JigsawStart {
                at,
                pool: &pool,
                target: &target,
                levels: depth,
                keep_jigsaws: false,
                seed,
                packs: None,
            };
            let view = seen(ctx, handle);
            (
                generators.place_jigsaw(&world, &order, &view)?,
                String::from("Failed to generate jigsaw"),
                "Failed to generate jigsaw",
                format!("Generated jigsaw at {here}"),
            )
        }
        Placing::Structure(structure) => {
            let id = namespaced(structure);
            let view = seen(ctx, handle);
            (
                generators.place_structure(&world, &id, at, &view)?,
                format!("There is no structure with type \"{id}\""),
                "Failed to generate structure",
                format!("Generated structure \"{id}\" at {here}"),
            )
        }
        Placing::Template(order) => template(ctx, generators, &world, handle, (at, seed), order)?,
    };
    match outcome {
        Outcome::Unknown => Err(Error::new(unknown)),
        Outcome::Failed => Err(Error::new(failed)),
        Outcome::Unloaded => Err(not_loaded()),
        Outcome::Built(built) => {
            write(ctx, handle, built)?;
            Ok(said)
        }
    }
}

/// `/place template`. As vanilla, a structure that a structure block saved wins over a data
/// pack's, and both win over vanilla's template.
fn template(
    ctx: &mut Ctx,
    generators: &mut Generators,
    world: &WorldCtx,
    handle: WorldHandle,
    (at, seed): ([i32; 3], i64),
    order: TemplateOrder<'_>,
) -> Result<Done, Error> {
    let id = namespaced(order.template);
    let file = match structures::saved(&id)? {
        Some(file) => Some(file),
        None => pack_template(&id)?,
    };
    let order = TemplateOrder {
        template: &id,
        at,
        seed: if order.seed == 0 { seed } else { order.seed },
        ..order
    };
    let [x, y, z] = at;
    let view = seen(ctx, handle);
    Ok((
        generators.place_template(world, &order, file.as_deref(), &view)?,
        format!("There is no template with ID \"{id}\""),
        "Failed to place template",
        format!("Loaded template \"{id}\" at {x}, {y}, {z}"),
    ))
}

fn seen(ctx: &mut Ctx, world: WorldHandle) -> Seen<'_> {
    Seen {
        ctx: RefCell::new(ctx),
        world,
    }
}

/// The structure file of a data pack with the ID `id`, if a pack has one.
fn pack_template(id: &str) -> Result<Option<Vec<u8>>, Error> {
    let Some((namespace, path)) = id.split_once(':') else {
        return Ok(None);
    };
    data_packs::read(&format!("data/{namespace}/structure/{path}.nbt"))
}

/// Writes the blocks and block entities without telling the neighbours, as the copy holds
/// their shapes already, and then the entities.
fn write(ctx: &mut Ctx, world: WorldHandle, built: Built) -> Result<(), Error> {
    let blocks = built.blocks.into_iter();
    let blocks = blocks.map(|(at, state)| (at, BlockState(state))).collect();
    let block_entities = built.block_entities.into_iter();
    let block_entities = block_entities
        .map(|(at, data)| BlockEntity {
            at: at.into(),
            nbt: nbt::write_unnamed(&data),
        })
        .collect();
    ctx.build(world, blocks, block_entities, false)?;
    let entities: Vec<Entity> = built.entities.into_iter().filter_map(entity).collect();
    ctx.restore_entities(world, [0, 0, 0], &entities)
}

/// An entity of vanilla's saved data, at its position in the world.
fn entity((block, mut data): ([i32; 3], Compound)) -> Option<Entity> {
    let Some(Tag::String(id)) = data.remove("id") else {
        return None;
    };
    let pos = match data.remove("Pos") {
        Some(Tag::List(pos)) => match pos[..] {
            [Tag::Double(x), Tag::Double(y), Tag::Double(z)] => [x, y, z],
            _ => return None,
        },
        _ => block.map(f64::from),
    };
    Some(Entity {
        pos: pos.into(),
        id,
        data: nbt::write_unnamed(&data),
    })
}
