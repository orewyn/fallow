//! The recorded cases of vanilla in a part's `tests/vanilla`, each played on an instance of
//! its own with the plugin under test. `cargo xtask record <part> --accept-eula` records them.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "only tests link this, and a test fails loudly"
)]

use std::fs;
use std::path::Path;

use serde_json::Value;

mod case;
mod items;
mod play;
mod player;
mod script;

use case::Case;

/// Plays every case of the part whose folder is `part`. `item_id` is the number of an item
/// in the registry, which a player sees in a container.
///
/// # Panics
///
/// When a case differs from vanilla, or a file of it cannot be read.
pub fn every_case_matches_vanilla(part: &str, item_id: &dyn Fn(&str) -> i32) {
    let tests = Path::new(part).join("tests/vanilla");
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
            let found = play::play(&case, item_id);
            found
                .into_iter()
                .map(move |f| format!("{}: {f}", name.display()))
        })
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
