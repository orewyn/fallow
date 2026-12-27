//! A template at a position that moves to its height.

use crate::sync::Cell;
use alloc::string::String;
use alloc::vec::Vec;

use orewyn::chunks::structures::CodedPiece;
use orewyn::chunks::{Compound, Tag};

use crate::data::DataError;
use crate::features::ChunkData;
use crate::features::feature::Ctx;
use crate::features::template::{PlaceRandom, Placement, Processor, place};
use crate::structure::coded::Frame;
use crate::structure::{BBox, Direction, Pos, Rotation, Site};

/// One template of a structure piece.
#[derive(Debug)]
pub(crate) struct TemplateSpot {
    name: String,
    /// The size before rotation.
    pub(super) size: Pos,
    position: Cell<Pos>,
    /// The height it was laid out at.
    layout: i32,
    pub(super) rotation: Rotation,
    pivot: Pos,
}

impl TemplateSpot {
    pub(crate) fn new(
        name: String,
        size: Pos,
        position: Pos,
        rotation: Rotation,
        pivot: Pos,
    ) -> Self {
        Self {
            name,
            size,
            position: Cell::new(position),
            layout: position[1],
            rotation,
            pivot,
        }
    }

    /// Where the template goes.
    pub(super) fn position(&self) -> Pos {
        self.position.get()
    }

    /// Moves the template to the height `y`.
    pub(super) fn set_height(&self, y: i32) {
        let [x, _, z] = self.position.get();
        self.position.set([x, y, z]);
    }

    /// Where the height of this template is kept: where it was laid out, told apart by its
    /// name from the other layers of a cold ruin.
    fn key(&self) -> Pos {
        let [x, _, z] = self.position.get();
        let name = self.name.bytes().fold(0_i32, |hash, b| {
            hash.wrapping_mul(31).wrapping_add(i32::from(b))
        });
        [x, name, z]
    }

    /// The height that `chunk` says the template settled at.
    pub(super) fn kept(&self, chunk: Option<&ChunkData>) -> Option<i32> {
        chunk?.note(self.key()).map(|[y, _]| y)
    }

    /// The height that the chunk being decorated holds for the template.
    pub(super) fn noted(&self, ctx: &Ctx<'_>) -> Option<i32> {
        ctx.region.note(self.key()).map(|[y, _]| y)
    }

    /// Puts the template where `chunk` says it settled, or where it was laid out.
    pub(super) fn restore(&self, chunk: Option<&ChunkData>) {
        self.set_height(self.kept(chunk).unwrap_or(self.layout));
    }

    /// Moves the template to the height `y`, and keeps that in the chunks it meets and those
    /// beside them, among which is the one that saves its start.
    pub(super) fn keep_at(&self, ctx: &mut Ctx<'_>, y: i32) {
        let key = self.key();
        self.set_height(y);
        let b = self.bbox();
        let chunks = (
            ((b.min[0] >> 4) - 1, (b.min[2] >> 4) - 1),
            ((b.max[0] >> 4) + 1, (b.max[2] >> 4) + 1),
        );
        ctx.region.keep_note(key, [y, 0], chunks);
    }

    /// The bounding box of a placed template.
    pub(super) fn bbox(&self) -> BBox {
        let [x, y, z] = self.position.get();
        let turn = |p: Pos| {
            let from = [p[0] - self.pivot[0], p[1], p[2] - self.pivot[2]];
            let [dx, dy, dz] = self.rotation.apply(from);
            [x + dx + self.pivot[0], y + dy, z + dz + self.pivot[2]]
        };
        let [w, h, d] = self.size;
        BBox::around(turn([0; 3]), turn([w - 1, h - 1, d - 1]))
    }

    /// Places the template's blocks of the chunk and
    /// returns its data markers there.
    pub(super) fn place(
        &self,
        ctx: &mut Ctx<'_>,
        site: &Site,
        processors: &[Processor],
    ) -> Result<Vec<(Pos, String)>, DataError> {
        let template = ctx.lib.template(&self.name)?;
        let at = self.position.get();
        let BBox { min, max } = site.chunk_box;
        let placement = Placement {
            pivot: self.pivot,
            bounds: Some((min, max)),
            reference: site.pivot,
            random: PlaceRandom::Position,
            known_shape: false,
            ..Placement::new(self.rotation, processors)
        };
        if !place(ctx, &template, at, &placement) {
            return Ok(Vec::new());
        }
        Ok(template.markers(ctx, at, &placement))
    }

    /// `Rotation`'s name, as saved.
    pub(super) fn rotation_name(&self) -> &'static str {
        match self.rotation {
            Rotation::None => "NONE",
            Rotation::Clockwise90 => "CLOCKWISE_90",
            Rotation::Clockwise180 => "CLOCKWISE_180",
            Rotation::Counterclockwise90 => "COUNTERCLOCKWISE_90",
        }
    }

    /// The saved form of the piece type `id`, with its own keys in `data`.
    pub(super) fn saved(&self, id: &'static str, mut data: Compound) -> CodedPiece {
        let [x, y, z] = self.position.get();
        for (key, value) in [("TPX", x), ("TPY", y), ("TPZ", z)] {
            data.insert(key.into(), Tag::Int(value));
        }
        data.insert("Template".into(), Tag::String(self.name.clone()));
        data.insert("Rot".into(), Tag::String(self.rotation_name().into()));
        Frame::new(self.bbox(), Some(Direction::North), 0).saved(id, data)
    }
}
