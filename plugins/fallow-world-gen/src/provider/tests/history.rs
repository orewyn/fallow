//! A served chunk does not depend on what its generator, or another in the process, did before.

use crate::sync::Mutex;
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::codec::encode_chunk;
use orewyn::chunks::provider::{WorldCtx, WorldGenerator};
use orewyn::chunks::{BiomeRegistry, BlockRegistry, Status};

use super::super::VanillaGenerator;
use super::shared::Kept;
use super::{empty, setup};
use crate::cache::{Cache, Shareable as _};

const SEED: i64 = 12345;

fn world() -> WorldCtx {
    WorldCtx {
        world: "minecraft:overworld".into(),
        seed: SEED,
        structures: true,
        dimension: "minecraft:overworld".into(),
        preset: orewyn::chunks::Preset::Normal,
    }
}

/// One copy of the plugin: its own state, over the values that all copies share.
struct Copy(Arc<Kept>);

impl Cache for Copy {
    fn get(&self, key: &[u8]) -> Option<Vec<u8>> {
        self.0.get(key)
    }

    fn claim(&self, key: &[u8]) -> bool {
        self.0.claim(key)
    }

    fn wait(&self, key: &[u8]) -> Option<Vec<u8>> {
        self.0.wait(key)
    }

    fn put(&self, key: &[u8], value: &[u8]) {
        self.0.put(key, value);
    }
}

fn serve(
    g: &VanillaGenerator,
    blocks: &BlockRegistry,
    biomes: &BiomeRegistry,
    (x, z): (i32, i32),
) -> Vec<u8> {
    let empty = empty(blocks, biomes, x, z);
    encode_chunk(&g.generate(&world(), empty, Status::Features, &[]).unwrap())
}

/// A copy that takes the decorations from another never places the pieces itself, and saves
/// them at the height that the other settled.
#[test]
fn a_copy_saves_a_settled_structure_as_the_copy_that_decorated_it() {
    let kept = Arc::new(Kept::default());
    let copy = || {
        let (g, blocks, biomes) = setup();
        let cache: Arc<dyn Cache> = Arc::new(Copy(Arc::clone(&kept)));
        (g.sharing(cache), blocks, biomes)
    };
    for structure in [
        "minecraft:shipwreck",
        "minecraft:ocean_ruin_cold",
        "minecraft:buried_treasure",
    ] {
        let (first, blocks, biomes) = copy();
        let found = first.locate_structure(&world(), structure, [0; 3], 100);
        let [x, _, z] = found.unwrap().unwrap();
        let chunk = (x >> 4, z >> 4);
        let made = serve(&first, &blocks, &biomes, chunk);
        let (second, ..) = copy();
        let taken = serve(&second, &blocks, &biomes, chunk);
        assert!(made == taken, "{structure} in chunk {chunk:?}");
    }
}

/// Lets another generator of the same state decorate a chunk while the first is between
/// making its terrain and decorating it.
struct Meddling {
    kept: Kept,
    other: Mutex<Option<Arc<VanillaGenerator>>>,
    at: (i32, i32),
}

impl Cache for Meddling {
    fn get(&self, key: &[u8]) -> Option<Vec<u8>> {
        self.kept.get(key)
    }

    fn claim(&self, key: &[u8]) -> bool {
        self.kept.claim(key)
    }

    fn wait(&self, key: &[u8]) -> Option<Vec<u8>> {
        self.kept.wait(key)
    }

    fn put(&self, key: &[u8], value: &[u8]) {
        let other = self.other.lock().take();
        if let Some(other) = other {
            decorate(&other, self.at);
        }
        self.kept.put(key, value);
    }
}

fn decorate(g: &VanillaGenerator, at: (i32, i32)) -> Vec<u8> {
    g.with_local(SEED, false, |local| {
        g.decoration(local, false, at).unwrap().to_bytes()
    })
    .unwrap()
}

/// Generators of one world share their state in a thread, as a test process with several
/// threads does; a decoration that another ran in it must not count for one's own.
#[test]
fn a_decoration_is_whole_after_another_generator_ran_the_same_one() {
    // A chunk of the first turn: its decoration needs no other.
    let at = (6, -3);
    let expected = decorate(&setup().0, at);
    let meddling = Arc::new(Meddling {
        kept: Kept::default(),
        other: Mutex::new(None),
        at,
    });
    let sharing = || {
        let cache: Arc<dyn Cache> = Arc::<Meddling>::clone(&meddling);
        setup().0.sharing(cache)
    };
    let first = sharing();
    *meddling.other.lock() = Some(Arc::new(sharing()));
    let got = decorate(&first, at);
    assert!(meddling.other.lock().is_none(), "the other never ran");
    assert!(
        got == expected,
        "the decoration lost what the other had marked"
    );
}
