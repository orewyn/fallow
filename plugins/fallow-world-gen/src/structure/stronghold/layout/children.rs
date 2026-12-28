//! Where each piece's doors lead, and which room is drawn behind one.

use super::{Builder, Kind};
use crate::structure::foot::{Side, foot};
use crate::structure::geom::{Direction, Pos};
use crate::structure::stronghold::weights::Shape;
use alloc::vec::Vec;

/// How far a room's door may be from the start's corner, and how deep the layout goes.
const RANGE: i32 = 112;
const MAX_DEPTH: i32 = 50;

impl Builder {
    /// The children of the piece at `index`.
    pub(super) fn children(&mut self, index: usize) {
        use Side::{Forward, Left, Right};
        let facing = self.pieces[index].frame.orientation;
        // `zOffA` and `zOffB` of the five crossing count from its other end when it faces
        // west or north.
        let flipped = matches!(facing, Some(Direction::West | Direction::North));
        let (near, far) = if flipped { (5, 3) } else { (3, 5) };
        // A turn that faces north or east opens on the side it is named after.
        let ahead = matches!(facing, Some(Direction::North | Direction::East));
        let exits: &[(bool, Side)] = &match self.pieces[index].kind {
            Kind::Start => {
                self.imposed = Some(Shape::Crossing);
                [(true, Forward(1, 1))].to_vec()
            }
            Kind::Stairs | Kind::Prison | Kind::StraightStairs | Kind::ChestCorridor => {
                [(true, Forward(1, 1))].to_vec()
            }
            Kind::Straight { left, right } => [
                (true, Forward(1, 1)),
                (left, Left(1, 2)),
                (right, Right(1, 2)),
            ]
            .to_vec(),
            Kind::LeftTurn => [(true, if ahead { Left(1, 1) } else { Right(1, 1) })].to_vec(),
            Kind::RightTurn => [(true, if ahead { Right(1, 1) } else { Left(1, 1) })].to_vec(),
            Kind::Room { .. } => [
                (true, Forward(4, 1)),
                (true, Left(1, 4)),
                (true, Right(1, 4)),
            ]
            .to_vec(),
            Kind::Crossing {
                left_low,
                left_high,
                right_low,
                right_high,
            } => [
                (true, Forward(5, 1)),
                (left_low, Left(near, 1)),
                (left_high, Left(far, 7)),
                (right_low, Right(near, 1)),
                (right_high, Right(far, 7)),
            ]
            .to_vec(),
            Kind::Library { .. } | Kind::Portal | Kind::Filler { .. } => Vec::new(),
        };
        let frame = &self.pieces[index].frame;
        let (bbox, depth) = (frame.bbox(), frame.depth);
        let facing = facing.unwrap_or(Direction::North);
        for &(open, side) in exits {
            if open {
                let door = foot(bbox, facing, side);
                self.add(door.at, door.facing, depth);
            }
        }
    }

    /// Generates and adds a piece behind the door at `foot` of a piece at `depth`.
    fn add(&mut self, foot: Pos, direction: Direction, depth: i32) {
        let start = self.pieces[0].frame.bbox().min;
        let near = (foot[0] - start[0]).abs() <= RANGE && (foot[2] - start[2]).abs() <= RANGE;
        if depth > MAX_DEPTH || !near {
            return;
        }
        if let Some(piece) = self.draw(foot, direction, depth + 1) {
            self.pending.push(self.pieces.len());
            self.pieces.push(piece);
        }
    }
}
