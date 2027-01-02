//! The floor plan ([`grid`]) and the templates that fill it.

use alloc::borrow::ToOwned as _;
use alloc::vec::Vec;
mod grid;
mod identify;
mod mobs;
mod names;
mod place;
mod roof;
mod rooms;
mod third;

use alloc::sync::Arc;

use orewyn::chunks::{Compound, Tag};

use super::geom::{BBox, Direction, Mirror, Pos, Rotation, add};
use super::library::Library;
use super::piece::{AfterPlace, Site, StructurePiece};
use crate::data::DataError;
use crate::features::Class;
use crate::features::feature::Ctx;
use crate::features::flag;
use crate::features::template_piece::{TemplatePiece, TemplateType, template_box};
use crate::random::{LegacyRandom, RandomSource};

const LOOT: &str = "minecraft:chests/woodland_mansion";

/// The pieces placed so far.
struct Pieces<'a> {
    library: &'a Library,
    out: Vec<Arc<dyn StructurePiece>>,
}

impl Pieces<'_> {
    fn add(&mut self, name: &str, at: Pos, rotation: Rotation) -> Result<(), DataError> {
        self.mirrored(name, at, rotation, Mirror::None)
    }

    fn mirrored(
        &mut self,
        name: &str,
        position: Pos,
        rotation: Rotation,
        mirror: Mirror,
    ) -> Result<(), DataError> {
        let id = format!("minecraft:woodland_mansion/{name}");
        let size = self.library.template(&id)?.size;
        self.out.push(Arc::new(TemplatePiece {
            folder: "woodland_mansion",
            name: name.to_owned(),
            position,
            rotation,
            mirror,
            ignore: &["minecraft:structure_block"],
            depth: 0,
            bbox: template_box(position, size, mirror, rotation),
            kind: Arc::new(Mansion),
        }));
        Ok(())
    }
}

/// `pos.relative(rotation.rotate(direction), by)`.
fn go(pos: Pos, rotation: Rotation, direction: Direction, by: i32) -> Pos {
    let step = rotation.turn(direction).step();
    add(pos, step.map(|v| v * by))
}

/// `pos` moved east, then south, in the mansion's turn.
fn moved(pos: Pos, rotation: Rotation, east: i32, south: i32) -> Pos {
    let pos = go(pos, rotation, Direction::East, east);
    go(pos, rotation, Direction::South, south)
}

/// The pieces of the mansion whose entrance is at `origin`.
pub(super) fn layout(
    library: &Library,
    origin: Pos,
    rotation: Rotation,
    mut random: LegacyRandom,
) -> Result<Vec<Arc<dyn StructurePiece>>, DataError> {
    let plan = grid::Plan::new(&mut random);
    let mut pieces = Pieces {
        library,
        out: Vec::new(),
    };
    place::mansion(&mut pieces, &plan, (origin, rotation), &mut random)?;
    Ok(pieces.out)
}

#[derive(Debug)]
struct Mansion;

/// The way a chest marker turns its chest, before the piece turns.
fn chest_facing(marker: &str) -> Option<Direction> {
    Some(match marker {
        "ChestWest" => Direction::West,
        "ChestEast" => Direction::East,
        "ChestSouth" => Direction::South,
        "ChestNorth" => Direction::North,
        _ => return None,
    })
}

impl TemplateType for Mansion {
    fn id(&self) -> &'static str {
        "minecraft:wmp"
    }

    fn save(&self, piece: &TemplatePiece, data: &mut Compound) {
        let turn = piece.rotation.saved_name().to_owned();
        data.insert("Rot".to_owned(), Tag::String(turn));
        let flip = piece.mirror.saved_name().to_owned();
        data.insert("Mi".to_owned(), Tag::String(flip));
    }

    // ponytail: evokers, vindicators and allays are entities, which generation does not make
    // yet; only the air at their markers is written and their random draws are made.
    fn marker(
        &self,
        ctx: &mut Ctx<'_>,
        site: &Site,
        piece: &TemplatePiece,
        name: &str,
        [x, y, z]: Pos,
    ) {
        let shared = Arc::clone(&ctx.region.shared);
        let registry = &shared.registry;
        if name.starts_with("Chest") {
            let there = ctx.region.get(x, y, z);
            let chest = registry.default_state("minecraft:chest");
            let Some(mut chest) = chest.filter(|_| registry.name(there) != "minecraft:chest")
            else {
                return;
            };
            if let Some(facing) = chest_facing(name) {
                chest = registry.with(chest, "facing", piece.rotation.turn(facing).name());
            }
            if site.chunk_box.contains([x, y, z]) {
                ctx.region.set(x, y, z, chest);
                let seed = ctx.random.next_long();
                ctx.region.set_loot([x, y, z], LOOT, seed);
            }
        } else if site.chunk_box.contains([x, y, z])
            && let Some(mobs) = mobs::Marker::named(name)
            && let Some(air) = registry.default_state("minecraft:air")
        {
            if let Some(random) = ctx.region.level_random() {
                mobs.draw(random);
            }
            ctx.region.set(x, y, z, air);
        }
    }
}

/// Cobblestone under the mansion down to the ground.
#[derive(Debug)]
pub(super) struct Foundation;

impl AfterPlace for Foundation {
    fn after_place(
        &self,
        ctx: &mut Ctx<'_>,
        site: &Site,
        pieces: &[Arc<dyn StructurePiece>],
    ) -> Result<(), DataError> {
        let boxes = pieces.iter().map(|p| p.bounding_box());
        let Some(all) = boxes.clone().reduce(BBox::union) else {
            return Ok(());
        };
        let shared = Arc::clone(&ctx.region.shared);
        let registry = &shared.registry;
        let Some(cobblestone) = registry.default_state("minecraft:cobblestone") else {
            return Ok(());
        };
        let bottom = ctx.region.min_y();
        let start = all.min[1];
        let BBox { min, max } = site.chunk_box;
        // Only these can hold a position of this chunk.
        let near: Vec<BBox> = boxes.filter(|b| b.intersects(&site.chunk_box)).collect();
        for x in min[0].max(all.min[0])..=max[0].min(all.max[0]) {
            for z in min[2].max(all.min[2])..=max[2].min(all.max[2]) {
                let at = [x, start, z];
                if !near.iter().any(|b| b.contains(at))
                    || registry.has(ctx.region.get(x, start, z), flag::AIR)
                {
                    continue;
                }
                for y in (bottom + 1..start).rev() {
                    let there = ctx.region.get(x, y, z);
                    if !registry.has(there, flag::AIR) && !registry.is_class(there, Class::Liquid) {
                        break;
                    }
                    ctx.region.set(x, y, z, cobblestone);
                }
            }
        }
        Ok(())
    }
}
