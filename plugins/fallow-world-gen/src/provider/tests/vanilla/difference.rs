//! A block that is not vanilla's, and whether vanilla's fluid ticks alone explain it.

use alloc::format;
use alloc::string::String;
use core::fmt;

use orewyn::chunks::BlockRegistry;

/// One block of a served chunk that is not that of the recording.
pub(super) struct Difference {
    pub(super) at: (i32, i32, i32),
    /// The served block and vanilla's, as `name[properties]`.
    pub(super) got: String,
    pub(super) want: String,
    /// Whether vanilla has water sources on two or more sides of the block, which is when a
    /// fluid tick makes a source in it.
    pub(super) between_sources: bool,
    /// Whether the block below is a plant that water washed away.
    pub(super) on_washed: bool,
    /// Whether vanilla has a bubble column under the block, which a fluid tick made.
    pub(super) over_bubbles: bool,
}

impl Difference {
    /// Whether vanilla's fluid ticks made the difference: they run after generation, so water
    /// and lava have flowed (into air, or over plants), lava that water reached has hardened
    /// into obsidian, water over magma or soul sand has become a bubble column, water
    /// between two sources has filled a block that holds water, and a merged tip over a new
    /// bubble column has seen that it has no partner.
    pub(super) fn by_fluid_ticks(&self) -> bool {
        let (got, want) = (self.got.as_str(), self.want.as_str());
        let air = got.starts_with("minecraft:air[") || got.starts_with("minecraft:cave_air[");
        let fluid = want.starts_with("minecraft:water[") || want.starts_with("minecraft:lava[");
        let bubbled =
            want.starts_with("minecraft:bubble_column[") && got.starts_with("minecraft:water[");
        // Generation places sources only, so a fluid at another level has flowed.
        let flowed = fluid && !want.contains("[level=0]");
        let hardened =
            got.starts_with("minecraft:lava[") && want.starts_with("minecraft:obsidian[");
        let filled = self.between_sources
            && got.contains("waterlogged=false")
            && got.replace("waterlogged=false", "waterlogged=true") == want;
        let alone = self.over_bubbles
            && got.contains("thickness=tip_merge")
            && got.replace("thickness=tip_merge", "thickness=tip") == want;
        air && fluid || flowed || hardened || bubbled || filled || alone || self.washed_away()
    }

    /// Whether water between two sources washed a plant away: vanilla has a source where the
    /// plant was, and air where its upper half was.
    fn washed_away(&self) -> bool {
        let got = self.got.as_str();
        let plant = ["short_grass[", "fern[", "tall_grass[half=lower"]
            .iter()
            .any(|plant| {
                got.strip_prefix("minecraft:")
                    .is_some_and(|g| g.starts_with(plant))
            });
        let lower = plant && self.between_sources && self.want == "minecraft:water[level=0]";
        let upper = got == "minecraft:tall_grass[half=upper]"
            && self.on_washed
            && self.want == "minecraft:air[]";
        lower || upper
    }
}

impl fmt::Debug for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (x, y, z) = self.at;
        let text = format!("{x} {y} {z}: {}, vanilla has {}", self.got, self.want);
        fmt::Debug::fmt(&text, f)
    }
}

/// Whether two or more of the four blocks beside `index` are water sources. A side outside
/// the chunk does not count.
pub(super) fn between_sources(blocks: &[u32], index: usize, registry: &BlockRegistry) -> bool {
    let (x, z) = (index % 16, index / 16 % 16);
    let sides = [
        (x > 0).then(|| index - 1),
        (x < 15).then(|| index + 1),
        (z > 0).then(|| index - 16),
        (z < 15).then(|| index + 16),
    ];
    let source = registry.state_id("minecraft:water", &[("level", "0")]);
    let sources = sides.into_iter().flatten();
    sources
        .filter(|&side| blocks.get(side).copied() == source)
        .count()
        >= 2
}

/// Whether the block under `index` is a bubble column.
pub(super) fn over_bubbles(blocks: &[u32], index: usize, registry: &BlockRegistry) -> bool {
    let below = index.checked_sub(256).and_then(|below| blocks.get(below));
    below.and_then(|&id| registry.block_name(id)) == Some("minecraft:bubble_column")
}

#[test]
fn only_a_merged_tip_over_bubbles_is_parted_by_a_fluid_tick() {
    let dripstone = |got: &str, over_bubbles| Difference {
        at: (0, 0, 0),
        got: format!("minecraft:pointed_dripstone[thickness={got}]"),
        want: "minecraft:pointed_dripstone[thickness=tip]".into(),
        between_sources: false,
        on_washed: false,
        over_bubbles,
    };
    assert!(dripstone("tip_merge", true).by_fluid_ticks());
    assert!(!dripstone("tip_merge", false).by_fluid_ticks());
    assert!(!dripstone("frustum", true).by_fluid_ticks());
}

#[test]
fn only_a_block_between_two_sources_is_filled_by_a_fluid_tick() {
    let dripstone = |waterlogged: bool, between_sources| Difference {
        at: (0, 0, 0),
        got: format!("minecraft:pointed_dripstone[waterlogged={}]", !waterlogged),
        want: format!("minecraft:pointed_dripstone[waterlogged={waterlogged}]"),
        between_sources,
        on_washed: false,
        over_bubbles: false,
    };
    assert!(dripstone(true, true).by_fluid_ticks());
    assert!(!dripstone(true, false).by_fluid_ticks());
    // A tick never drains a block.
    assert!(!dripstone(false, true).by_fluid_ticks());
}

#[test]
fn only_a_plant_between_two_sources_is_washed_away() {
    let plant = |got: &str, want: &str, between_sources, on_washed| Difference {
        at: (0, 0, 0),
        got: format!("minecraft:{got}"),
        want: format!("minecraft:{want}"),
        between_sources,
        on_washed,
        over_bubbles: false,
    };
    let water = "water[level=0]";
    assert!(plant("short_grass[]", water, true, false).by_fluid_ticks());
    assert!(plant("tall_grass[half=upper]", "air[]", false, true).by_fluid_ticks());
    assert!(!plant("short_grass[]", water, false, false).by_fluid_ticks());
    assert!(!plant("short_grass[]", "air[]", true, false).by_fluid_ticks());
    assert!(!plant("tall_grass[half=upper]", "air[]", false, false).by_fluid_ticks());
}
