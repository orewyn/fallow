use super::boxes::BoxSpec;
use super::{BBox, Direction, Frame, Site};

#[test]
fn local_coordinates_follow_the_orientation() {
    let bbox = BBox {
        min: [10, 20, 30],
        max: [14, 25, 38],
    };
    let cases = [
        (Some(Direction::North), [11, 22, 35]),
        (Some(Direction::South), [11, 22, 33]),
        (Some(Direction::West), [11, 22, 31]),
        (Some(Direction::East), [13, 22, 31]),
        (None, [1, 2, 3]),
    ];
    for (facing, want) in cases {
        let frame = Frame::new(bbox, facing, 0);
        assert_eq!(frame.world([1, 2, 3]), want, "{facing:?}");
    }
}

#[test]
fn an_oriented_box_swaps_width_and_depth() {
    let north = Frame::oriented_box([0, 0, 0], Direction::North, [5, 4, 9]);
    let east = Frame::oriented_box([0, 0, 0], Direction::East, [5, 4, 9]);
    assert_eq!((north.max, east.max), ([4, 3, 8], [8, 3, 4]));
}

/// Writers walk the part of a box that is in the chunk, not the whole box: their work grows
/// with the chunk and not with the structure. The part keeps vanilla's order.
#[test]
fn a_clipped_box_is_the_part_of_the_box_in_the_chunk() {
    let site = Site {
        chunk: (1, 1),
        chunk_box: BBox {
            min: [16, -63, 16],
            max: [31, 319, 31],
        },
        pivot: [0, 0, 0],
    };
    let bbox = BBox {
        min: [0, 40, 5],
        max: [58, 62, 63],
    };
    let spec = BoxSpec([0, 0, 0], [58, 22, 58]);
    let inside = |[x, y, z]: [i32; 3]| {
        let [min, max] = [site.chunk_box.min, site.chunk_box.max];
        (min[0]..=max[0]).contains(&x)
            && (min[1]..=max[1]).contains(&y)
            && (min[2]..=max[2]).contains(&z)
    };
    let facings = [
        Direction::North,
        Direction::South,
        Direction::West,
        Direction::East,
    ];
    for facing in facings.map(Some).into_iter().chain([None]) {
        let frame = Frame::new(bbox, facing, 0);
        let want: Vec<_> = spec
            .positions()
            .filter(|&at| inside(frame.world(at)))
            .collect();
        let got: Vec<_> = frame.clip(&site, spec).positions().collect();
        assert_eq!(got, want, "{facing:?}");
    }
}
