//! `OceanMonumentPieces`: the monument is one piece, the building, which holds a graph of
//! rooms and places its shell and then the rooms that meet the chunk.

use alloc::vec::Vec;
mod fit;
mod grid;
mod painter;
mod rooms;
mod shell;

use crate::math::java;
use alloc::sync::Arc;

use orewyn::chunks::Compound;
use orewyn::chunks::structures::SavedPiece;

use self::fit::{Room, furnish};
use self::grid::Grid;
use self::painter::Painter;
use super::coded::Frame;
use super::geom::{BBox, Direction, Pos};
use super::piece::{Site, StructurePiece};
use crate::data::DataError;
use crate::features::feature::Ctx;
use crate::random::{LegacyRandom, RandomSource};

/// `Direction.Plane.HORIZONTAL`.
const HORIZONTAL: [Direction; 4] = [
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
];

/// `MonumentBuilding`.
#[derive(Debug)]
pub(super) struct Building {
    frame: Frame,
    grid: Grid,
    rooms: Vec<Room>,
}

/// The building that starts in chunk `(cx, cz)`, drawn from the structure's random source.
pub(super) fn building(random: &mut LegacyRandom, (cx, cz): (i32, i32)) -> Arc<dyn StructurePiece> {
    let facing = HORIZONTAL[java::index(random.next_int_bounded(4))];
    Arc::new(Building::new(
        random,
        [cx * 16 - 29, 39, cz * 16 - 29],
        facing,
    ))
}

impl Building {
    fn new(random: &mut LegacyRandom, corner: Pos, facing: Direction) -> Self {
        let bbox = Frame::oriented_box(corner, facing, [58, 23, 58]);
        let frame = Frame::new(bbox, Some(facing), 0);
        let (grid, order) = Grid::new(random);
        let mut rooms = furnish(random, &grid, &order, facing);
        let offset = frame.world([9, 0, 22]);
        for room in &rooms {
            room.frame.move_by(offset);
        }
        let corners = |a, b| BBox::around(frame.world(a), frame.world(b));
        let wing = random.next_int();
        rooms.push(Room::wing(corners([1, 1, 1], [23, 8, 21]), facing, wing));
        let other = wing.wrapping_add(1);
        rooms.push(Room::wing(corners([34, 1, 1], [56, 8, 21]), facing, other));
        rooms.push(Room::penthouse(corners([22, 13, 22], [35, 17, 35]), facing));
        Self { frame, grid, rooms }
    }
}

impl StructurePiece for Building {
    fn bounding_box(&self) -> BBox {
        self.frame.bbox()
    }

    fn post_process(&self, ctx: &mut Ctx<'_>, site: &Site) -> Result<(), DataError> {
        let mut painter = Painter::new(&self.frame, ctx, site);
        shell::place(&mut painter);
        for room in &self.rooms {
            if room.frame.bbox().intersects(&site.chunk_box) {
                painter.reframe(&room.frame);
                rooms::place(&mut painter, &self.grid, room);
            }
        }
        Ok(())
    }

    fn save(&self) -> Option<SavedPiece> {
        let piece = self.frame.saved("minecraft:omb", Compound::default());
        Some(SavedPiece::Coded(piece))
    }
}
