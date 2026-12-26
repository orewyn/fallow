//! Generators that share a cache, as the copies of the plugin do.

use crate::sync::Mutex;
use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::codec::encode_chunk;
use orewyn::chunks::provider::{WorldCtx, WorldGenerator};
use orewyn::chunks::{BiomeRegistry, BlockRegistry, Status};

use super::super::VanillaGenerator;
use super::{empty, setup};
use crate::cache::Cache;

/// A cache that keeps every value, or none.
#[derive(Default)]
struct Kept {
    values: Mutex<BTreeMap<Vec<u8>, Vec<u8>>>,
    drops: bool,
    puts: Mutex<usize>,
}

impl Cache for Kept {
    fn get(&self, key: &[u8]) -> Option<Vec<u8>> {
        self.values.lock().get(key).cloned()
    }

    fn claim(&self, key: &[u8]) -> bool {
        !self.values.lock().contains_key(key)
    }

    fn wait(&self, key: &[u8]) -> Option<Vec<u8>> {
        self.get(key)
    }

    fn put(&self, key: &[u8], value: &[u8]) {
        *self.puts.lock() += 1;
        if !self.drops {
            self.values.lock().insert(key.to_vec(), value.to_vec());
        }
    }
}

const SERVED: [(i32, i32); 2] = [(5, -3), (6, -3)];

fn serve(g: &VanillaGenerator, blocks: &BlockRegistry, biomes: &BiomeRegistry) -> Vec<Vec<u8>> {
    let world = WorldCtx {
        world: "minecraft:overworld".into(),
        seed: 12345,
        structures: true,
        dimension: "minecraft:overworld".into(),
        preset: orewyn::chunks::Preset::Normal,
    };
    SERVED
        .iter()
        .map(|&(x, z)| {
            let empty = empty(blocks, biomes, x, z);
            let chunk = g.generate(&world, empty, Status::Features, &[]);
            encode_chunk(&chunk.unwrap())
        })
        .collect()
}

#[test]
fn chunks_are_the_same_with_a_shared_cache_and_one_that_drops_all() {
    let Some((alone, blocks, biomes)) = setup() else {
        eprintln!("skipped: no data/vanilla (run `cargo xtask extract-data`)");
        return;
    };
    let expected = serve(&alone, &blocks, &biomes);
    let sharing = |cache: &Arc<Kept>| {
        let (g, ..) = setup().unwrap();
        let cache: Arc<dyn Cache> = Arc::<Kept>::clone(cache);
        g.sharing(cache)
    };
    let kept = Arc::new(Kept::default());
    assert_eq!(serve(&sharing(&kept), &blocks, &biomes), expected);
    let made = *kept.puts.lock();
    assert!(made > 0);
    // A second copy takes everything from the first and makes nothing.
    assert_eq!(serve(&sharing(&kept), &blocks, &biomes), expected);
    assert_eq!(*kept.puts.lock(), made);
    let drops = Arc::new(Kept {
        drops: true,
        ..Kept::default()
    });
    assert_eq!(serve(&sharing(&drops), &blocks, &biomes), expected);
}
