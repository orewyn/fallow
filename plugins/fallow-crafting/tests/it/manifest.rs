//! What the manifest of the part asks for.

/// The start of the plugin reads every recipe, which takes far longer than the deadline that a
/// plugin gets unasked. A loaded machine then traps it.
#[test]
fn the_first_call_has_time_to_read_the_vanilla_data() {
    let manifest = include_str!("../../orewyn.toml");
    assert!(manifest.contains(
        "[plugin.limits]\n# The first call reads the vanilla data.\nhard-deadline-ms = 1000\n"
    ));
}
