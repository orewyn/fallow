//! A coded structure piece that is one structure template.

use alloc::borrow::ToOwned as _;
use alloc::string::String;
pub(crate) mod igloo;
pub(crate) mod ruined_portal;

use alloc::fmt;

use orewyn::chunks::structures::SavedPiece;
use orewyn::chunks::{Compound, Tag};
use serde_json::Value;

use super::feature::Ctx;
use super::region::ChunkData;
use super::template::{PlaceRandom, Placement, Processor, parse_processors, place};
use crate::data::DataError;
use crate::structure::coded::Frame;
use crate::structure::piece::{Site, StructurePiece};
use crate::structure::{BBox, Direction, Mirror, Pos, Rotation};

/// What sets one type of template piece apart.
pub(crate) trait TemplateType: Send + Sync + fmt::Debug {
    /// The piece type, such as `minecraft:ecp`.
    fn id(&self) -> &'static str;

    /// The keys that the type saves besides the template and its position.
    fn save(&self, piece: &TemplatePiece, data: &mut Compound);

    /// What a data marker inside the chunk places.
    fn marker(&self, ctx: &mut Ctx<'_>, site: &Site, piece: &TemplatePiece, name: &str, at: Pos);

    /// The template position that the turn goes around.
    fn pivot(&self) -> Pos {
        [0; 3]
    }

    /// Whether blocks set into water stay waterlogged.
    fn waterlogging(&self) -> bool {
        true
    }

    /// The processor list that runs after the ignored blocks, as the worldgen data writes one.
    fn processors(&self) -> Option<Value> {
        None
    }

    /// Where the template goes in this chunk and where it may write; `None` places nothing.
    fn target(&self, _: &mut Ctx<'_>, site: &Site, piece: &TemplatePiece) -> Option<(Pos, BBox)> {
        Some((piece.position, site.chunk_box))
    }

    /// What the type does once the template is placed at `position`.
    fn after(&self, _: &mut Ctx<'_>, _: &Site, _: &TemplatePiece, _: Pos) {}

    /// The box of the piece, which a type may have moved.
    fn bbox(&self, piece: &TemplatePiece) -> BBox {
        piece.bbox
    }

    /// Puts back what `post_process` settled, as `chunk` keeps it.
    fn restore(&self, _: &TemplatePiece, _: Option<&ChunkData>) {}
}

/// One placed template.
#[derive(Debug)]
pub(crate) struct TemplatePiece {
    /// The folder of the template, such as `end_city`.
    pub(crate) folder: &'static str,
    /// The template's name in the folder, which is what the piece saves.
    pub(crate) name: String,
    /// The template origin.
    pub(crate) position: Pos,
    pub(crate) rotation: Rotation,
    pub(crate) mirror: Mirror,
    /// The blocks of the template that are left out.
    pub(crate) ignore: &'static [&'static str],
    /// The generation depth of the piece.
    pub(crate) depth: i32,
    /// The box, from the template's size.
    pub(crate) bbox: BBox,
    pub(crate) kind: alloc::sync::Arc<dyn TemplateType>,
}

/// The bounding box of a template of `size`.
pub(crate) fn template_box(position: Pos, size: Pos, mirror: Mirror, rotation: Rotation) -> BBox {
    pivoted_box(position, size, mirror, rotation, [0; 3])
}

/// The box of a template of `size` at `position`, turned about `pivot`.
pub(crate) fn pivoted_box(
    position: Pos,
    size: Pos,
    mirror: Mirror,
    rotation: Rotation,
    pivot: Pos,
) -> BBox {
    let turned = Placement {
        mirror,
        pivot,
        ..Placement::new(rotation, &[])
    };
    let far = turned.transform(size.map(|v| v - 1));
    BBox::from_corners(turned.transform([0; 3]), far).moved(position)
}

impl StructurePiece for TemplatePiece {
    fn bounding_box(&self) -> BBox {
        self.kind.bbox(self)
    }

    fn restore(&self, chunk: Option<&ChunkData>) {
        self.kind.restore(self, chunk);
    }

    fn post_process(&self, ctx: &mut Ctx<'_>, site: &Site) -> Result<(), DataError> {
        let template = ctx
            .lib
            .template(&format!("minecraft:{}/{}", self.folder, self.name))?;
        let mut processors = vec![Processor::Ignore(self.ignore)];
        if let Some(list) = self.kind.processors() {
            processors.extend(parse_processors(ctx.lib, &list)?);
        }
        let Some((position, bounds)) = self.kind.target(ctx, site, self) else {
            return Ok(());
        };
        let placement = Placement {
            mirror: self.mirror,
            pivot: self.kind.pivot(),
            bounds: Some((bounds.min, bounds.max)),
            waterlogging: self.kind.waterlogging(),
            reference: site.pivot,
            random: PlaceRandom::Position,
            known_shape: false,
            ..Placement::new(self.rotation, &processors)
        };
        if place(ctx, &template, position, &placement) {
            for (at, name) in template.markers(ctx, position, &placement) {
                self.kind.marker(ctx, site, self, &name, at);
            }
            for ([x, y, z], name) in template.final_states(ctx, position, &placement) {
                let state = ctx.region.shared.registry.parse(&name);
                ctx.region.set(x, y, z, state.unwrap_or_default());
            }
            self.kind.after(ctx, site, self, position);
        }
        Ok(())
    }

    fn save(&self) -> Option<SavedPiece> {
        let [x, y, z] = self.position;
        let mut data: Compound = [("TPX", x), ("TPY", y), ("TPZ", z)]
            .into_iter()
            .map(|(key, v)| (key.to_owned(), Tag::Int(v)))
            .collect();
        data.insert("Template".to_owned(), Tag::String(self.name.clone()));
        self.kind.save(self, &mut data);
        // A template piece has the orientation north.
        let frame = Frame::new(self.kind.bbox(self), Some(Direction::North), self.depth);
        Some(SavedPiece::Coded(frame.saved(self.kind.id(), data)))
    }
}
