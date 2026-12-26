//! The recorded cases of vanilla in `tests/vanilla`, each played on an instance of its own
//! with the plugin. `cargo xtask record fallow-growth --accept-eula` records them.
//!
//! ponytail: only fallow-growth runs cases so far. A second part that records moves this
//! file and its two modules to `crates/`.

#![allow(clippy::unwrap_used, clippy::panic, reason = "a test fails loudly")]

use std::fs;
use std::path::Path;

use serde_json::Value;

mod case;
mod play;

use case::Case;

#[test]
fn every_recorded_case_matches_vanilla() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/vanilla");
    let mut names: Vec<_> = fs::read_dir(tests.join("cases"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    names.sort();
    assert!(!names.is_empty(), "no cases");
    let read = |path: &Path| -> Value {
        let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        serde_json::from_str(&text).unwrap()
    };
    let wrong: Vec<String> = names
        .iter()
        .flat_map(|name| {
            let case = Case::new(
                &read(&tests.join("cases").join(name)),
                &read(&tests.join("recordings").join(name)),
            );
            let found = play::play(&case);
            found
                .into_iter()
                .map(move |f| format!("{}: {f}", name.display()))
        })
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
