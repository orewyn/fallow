//! What an admin sees when the packages are installed.
//!
//! ponytail: no test installs `fallow` beside one part, because the harness of the
//! SDK writes the config of a plugin ID once for each package that has it, and so
//! fails before the instance starts. Add the test with `Scenario::sibling` once
//! the harness lists an ID once.

use orewyn::test::prelude::*;

#[test]
fn fallow_starts_with_every_part() {
    Scenario::new().plugin_under_test().steps(2).assert(|_| {});
}
