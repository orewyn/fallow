//! The chunks that `reference/record-chunks.sh structures` or `area` wrote outside the
//! repository.

use alloc::string::String;
use alloc::vec::Vec;

use orewyn::chunks::Preset;

use super::compare;
use crate::fs::PathBuf;
use crate::stem::Stem;

#[test]
#[ignore = "reads what `reference/record-chunks.sh structures` or `area` wrote to $FALLOW_RECORDINGS"]
fn recorded_structures_are_those_of_vanilla() {
    let folder = std::env::var("FALLOW_RECORDINGS").expect("FALLOW_RECORDINGS");
    let folder = PathBuf::from(folder);
    let mut differ = Vec::new();
    for file in crate::fs::read_dir(&folder).expect("the folder") {
        let name = String::from(file.name());
        let stem = match name.split('_').nth(1) {
            Some("overworld") => Stem::OVERWORLD,
            Some("nether") => Stem::NETHER,
            Some("end") => Stem::END,
            _ => continue,
        };
        let text = crate::fs::read_to_string(folder.join(&name)).expect("a recording");
        let mut found = compare(stem, Preset::Normal, &text);
        found.retain(|difference| !difference.by_fluid_ticks());
        std::println!("{name}: {} blocks differ {:#?}", found.len(), &*found);
        differ.extend((!found.is_empty()).then(|| name.clone()));
    }
    assert!(differ.is_empty(), "differ from vanilla: {differ:?}");
}
