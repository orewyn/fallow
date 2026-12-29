//! The rules of the library, as a caller sees them.

#![allow(clippy::unwrap_used, reason = "tests fail loudly")]

mod plugin;

use fallow_fishing::{Line, Sign, Spot, Surroundings, counts_as_fish, is_open_water, velocity};
use orewyn::random::Random;

const POOL: Surroundings = Surroundings {
    in_water: true,
    rain: false,
    sky: true,
};

/// The ticks until the first bite on `line`.
fn bite_after(line: &mut Line, around: Surroundings, random: &mut Random) -> Option<u32> {
    (1..10_000).find(|_| line.tick(around, || true, random) == Sign::Bite)
}

#[test]
fn a_fish_comes_bites_and_gets_away() {
    for seed in 0..100 {
        let mut random = Random::seeded(seed, 0, 0);
        let mut line = Line::new(0);
        // 100 to 600 ticks of waiting and 20 to 80 of swimming up.
        let ticks = bite_after(&mut line, POOL, &mut random).unwrap();
        assert!((121..=681).contains(&ticks), "{ticks}");
        let gone = (1..=40).find(|_| line.tick(POOL, || true, &mut random) == Sign::GotAway);
        assert!(gone.is_some_and(|t| t >= 20), "{gone:?}");
        assert!(!line.is_biting());
    }
}

#[test]
fn no_fish_comes_out_of_water_and_lure_shortens_the_wait() {
    let mut random = Random::seeded(1, 0, 0);
    let dry = Surroundings {
        in_water: false,
        ..POOL
    };
    assert_eq!(bite_after(&mut Line::new(0), dry, &mut random), None);
    let ticks = bite_after(&mut Line::new(5), POOL, &mut random).unwrap();
    assert!(ticks < 300, "{ticks}");
}

#[test]
fn water_that_closes_while_a_fish_comes_is_no_open_water() {
    let mut random = Random::seeded(2, 0, 0);
    let mut line = Line::new(0);
    while !matches!(line.tick(POOL, || false, &mut random), Sign::Bite) {}
    assert!(!line.is_open_water());
}

/// A pool with water up to `y = 0` and `block` at one place.
fn pool(block: [i32; 3], is: Spot) -> impl FnMut([i32; 3]) -> Spot {
    move |at| match at {
        _ if at == block => is,
        [_, y, _] if y <= 0 => Spot::Water,
        _ => Spot::Air,
    }
}

#[test]
fn open_water_is_four_clean_layers() {
    let open = |block, is| is_open_water([0, 0, 0], pool(block, is));
    assert!(open([3, 0, 0], Spot::Other));
    assert!(!open([2, 0, 2], Spot::Other));
    assert!(!open([0, 2, 0], Spot::Water), "water above air");
    assert!(
        !is_open_water([0, 3, 0], pool([9, 9, 9], Spot::Air)),
        "air below"
    );
}

#[test]
fn a_block_is_told_by_its_name() {
    assert_eq!(Spot::of("minecraft:water[level=0]"), Some(Spot::Water));
    assert_eq!(Spot::of("minecraft:water[level=3]"), Some(Spot::Other));
    assert_eq!(Spot::of("minecraft:lily_pad"), Some(Spot::Air));
    assert_eq!(Spot::of("minecraft:oak_stairs[waterlogged=true]"), None);
}

#[test]
fn a_catch_flies_towards_its_player_and_up() {
    let [x, y, z] = velocity([4.0, 63.0, 0.0], [0.0, 63.0, 0.0]);
    assert!((x + 0.4).abs() < 1e-9 && (y - 0.16).abs() < 1e-9 && z.abs() < 1e-9);
}

#[test]
fn a_catch_is_a_fish_when_the_merged_tag_holds_it() {
    let packs =
        |item: &str, tag: &str| Ok::<_, ()>(tag == "minecraft:fishes" && item == "pack:eel");
    assert_eq!(counts_as_fish("pack:eel", packs), Ok(true));
    assert_eq!(counts_as_fish("minecraft:stick", packs), Ok(false));
}
