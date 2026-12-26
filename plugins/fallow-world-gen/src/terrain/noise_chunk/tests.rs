use super::NoiseChunk;
use crate::data::WorldgenData;
use crate::density::{compile, noise_log};
use crate::fs::Path;
use crate::state::{Anchors, RandomState};
use crate::terrain::Block;
use crate::terrain::aquifer::{Aquifer, SeaFluidPicker};
use crate::volume::Volume;

/// The bounds that find the height and the cells under it share what they sample.
#[test]
fn a_chunk_samples_no_noise_volume_twice() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1");
    assert!(
        dir.exists(),
        "no vanilla data: run `cargo xtask extract-data`"
    );
    let data = WorldgenData::new(&dir);
    let settings = data
        .read("noise_settings", "overworld")
        .expect("noise settings");
    let state = RandomState::new(data, 1, Anchors::OVERWORLD);
    let final_density = compile(&state, &settings["noise_router"]["final_density"]).expect("df");
    let picker = SeaFluidPicker::new(63, Block::new("minecraft:water"));
    let volume = Volume::new([16, 384, 16], [0, -64, 0]);
    noise_log::take();
    let _ = NoiseChunk::new(volume, &final_density, Aquifer::Disabled(Box::new(picker)));
    let (all, repeated) = noise_log::take();
    assert!(all > 0);
    assert_eq!(repeated, 0, "of {all} noise volumes");
}
