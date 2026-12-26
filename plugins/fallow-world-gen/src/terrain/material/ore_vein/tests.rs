use crate::data::WorldgenData;
use crate::density::noise_log;
use crate::fs::Path;
use crate::state::{Anchors, RandomState};
use crate::terrain::Block;
use crate::terrain::material::{MaterialContext, MaterialRule, OreVeinRule, RuleEvaluator};
use crate::volume::Volume;

const VEINS: [&str; 2] = ["overworld/copper_ore_vein", "overworld/iron_ore_vein"];

fn overworld() -> (WorldgenData, RandomState) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1");
    assert!(
        dir.exists(),
        "no vanilla data: run `cargo xtask extract-data`"
    );
    let data = WorldgenData::new(&dir);
    let state = RandomState::new(data.clone(), 1, Anchors::OVERWORLD);
    (data, state)
}

fn vein(data: &WorldgenData, state: &RandomState, name: &str) -> OreVeinRule {
    let json = data.read("material_rule", name).expect("rule");
    OreVeinRule::from_json(state, &json).expect("ore")
}

/// The blocks that `eval` gives in the chunk at `(cx, cz)`, column by column from the top.
fn blocks(eval: &mut dyn RuleEvaluator, cx: i32, cz: i32) -> Vec<Option<Block>> {
    let ctx = MaterialContext::new();
    let mut out = Vec::new();
    for x in cx * 16..cx * 16 + 16 {
        for z in cz * 16..cz * 16 + 16 {
            out.extend((-64..320).rev().map(|y| eval.try_apply(&ctx, x, y, z)));
        }
    }
    out
}

/// A context without a chunk skips nothing: every block samples the functions at its point.
#[test]
fn skipping_where_no_vein_can_be_changes_no_block() {
    let (data, state) = overworld();
    for name in VEINS {
        let rule = vein(&data, &state, name);
        // The first chunks along X, up to one that has a vein.
        let found = (0..64).any(|cx| {
            let mut ctx = MaterialContext::new();
            ctx.set_chunk(Volume::new([16, 384, 16], [cx * 16, -64, 0]));
            let skipping = blocks(rule.compile(&mut ctx).as_mut(), cx, 0);
            if skipping.iter().all(Option::is_none) {
                return false;
            }
            let plain = blocks(rule.compile(&mut MaterialContext::new()).as_mut(), cx, 0);
            assert!(skipping == plain, "{name} differs in chunk {cx} 0");
            true
        });
        assert!(found, "no chunk with a vein of {name}");
    }
}

/// The bounds of both veins sample the noises that their densities share once.
#[test]
fn the_veins_of_a_chunk_sample_no_noise_volume_twice() {
    let (data, state) = overworld();
    let rules = VEINS.map(|name| vein(&data, &state, name));
    let mut ctx = MaterialContext::new();
    ctx.set_chunk(Volume::new([16, 384, 16], [0, -64, 0]));
    noise_log::take();
    for rule in &rules {
        rule.compile(&mut ctx);
    }
    let (all, repeated) = noise_log::take();
    assert!(all > 0);
    assert_eq!(repeated, 0, "of {all} noise volumes");
}
