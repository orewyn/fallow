//! The chance in percent that a composter gains a layer from each item, which the host does not
//! tell. The tiers of the `compostable` component of Minecraft 26.4.
// ponytail: written here from the item report, so a data pack cannot change it. Upgrade path: a
// host question for the chance of an item.

const LOW: &str = "acacia_leaves acacia_sapling azalea_leaves beetroot_seeds birch_leaves birch_sapling bush cactus_flower cherry_leaves cherry_sapling dark_oak_leaves dark_oak_sapling dried_kelp firefly_bush glow_berries hanging_roots jungle_leaves jungle_sapling kelp leaf_litter mangrove_leaves mangrove_propagule mangrove_roots melon_seeds moss_carpet oak_leaves oak_sapling orange_poplar_leaves pale_hanging_moss pale_moss_carpet pale_oak_leaves pale_oak_sapling pink_petals pitcher_pod poplar_sapling pumpkin_seeds red_poplar_leaves red_shrub seagrass short_dry_grass short_grass small_dripleaf spruce_leaves spruce_sapling sweet_berries tall_dry_grass torchflower_seeds wheat_seeds wildflowers yellow_poplar_leaves";
const LOW_MEDIUM: &str = "cactus dried_kelp_block flowering_azalea_leaves glow_lichen melon_slice nether_sprouts sugar_cane tall_grass twisting_vines vine weeping_vines";
const MEDIUM: &str = "allium apple azalea azure_bluet beetroot big_dripleaf blue_orchid brown_mushroom carrot carved_pumpkin closed_eyeblossom cocoa_beans cornflower crimson_fungus crimson_roots dandelion fern large_fern lilac lily_of_the_valley lily_pad melon moss_block mushroom_stem nether_wart open_eyeblossom orange_tulip oxeye_daisy pale_moss_block peony pink_tulip poppy potato pumpkin red_mushroom red_tulip rose_bush sea_pickle shelf_mushroom shroomlight spore_blossom sunflower warped_fungus warped_roots wheat white_tulip wither_rose";
const MEDIUM_HIGH: &str = "baked_potato bread brown_mushroom_block cookie flowering_azalea hay_block nether_wart_block pitcher_plant red_mushroom_block straw_bed torchflower warped_wart_block";
const ALWAYS: &str = "cake pumpkin_pie";

/// The chance in percent that a composter gains a layer from `item`, an ID such as
/// `minecraft:wheat_seeds`; 0 for an item that does not compost.
#[must_use]
pub fn compost_chance(item: &str) -> u8 {
    let Some(name) = item.strip_prefix("minecraft:") else {
        return 0;
    };
    [
        (LOW, 30),
        (LOW_MEDIUM, 50),
        (MEDIUM, 65),
        (MEDIUM_HIGH, 85),
        (ALWAYS, 100),
    ]
    .into_iter()
    .find(|(items, _)| items.split(' ').any(|i| i == name))
    .map_or(0, |(_, chance)| chance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_tier_has_its_chance() {
        let chances = ["wheat_seeds", "cactus", "apple", "bread", "cake", "stone"]
            .map(|item| compost_chance(&alloc::format!("minecraft:{item}")));
        assert_eq!(chances, [30, 50, 65, 85, 100, 0]);
    }
}
