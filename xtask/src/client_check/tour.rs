//! The places of the check: terrain, biomes, light and structures of each dimension.

use anyhow::{Result, ensure};

use super::instance::Instance;

pub(super) struct Step {
    pub(super) name: &'static str,
    dimension: &'static str,
    /// What `locate` looks for; the origin without it.
    find: Option<&'static str>,
    /// From the place that was found to the camera: blocks east, the height, blocks south.
    from: [i32; 3],
    /// Yaw and pitch of the camera: 180 looks north, a positive pitch looks down.
    look: [i32; 2],
    /// The time of day to set first.
    time: Option<&'static str>,
}

const fn step(name: &'static str, dimension: &'static str, find: Option<&'static str>) -> Step {
    Step {
        name,
        dimension,
        find,
        from: [0, 120, 48],
        look: [180, 35],
        time: None,
    }
}

impl Step {
    const fn at(mut self, from: [i32; 3], look: [i32; 2]) -> Self {
        self.from = from;
        self.look = look;
        self
    }

    const fn when(mut self, time: &'static str) -> Self {
        self.time = Some(time);
        self
    }
}

const STEPS: [Step; 13] = [
    step("overworld-terrain", "overworld", None)
        .at([0, 170, 0], [180, 30])
        .when("noon"),
    step("jungle", "overworld", Some("biome minecraft:jungle")),
    step("desert", "overworld", Some("biome minecraft:desert")),
    step(
        "village",
        "overworld",
        Some("structure minecraft:village_plains"),
    )
    .at([0, 180, 60], [180, 55]),
    step(
        "monument",
        "overworld",
        Some("structure minecraft:monument"),
    )
    .at([0, 90, 48], [180, 40]),
    step(
        "village-at-night",
        "overworld",
        Some("structure minecraft:village_plains"),
    )
    .at([0, 150, 40], [180, 55])
    .when("midnight"),
    step("nether-terrain", "the_nether", None).at([0, 90, 0], [180, 25]),
    step(
        "warped-forest",
        "the_nether",
        Some("biome minecraft:warped_forest"),
    )
    .at([0, 80, 24], [180, 20]),
    step(
        "fortress",
        "the_nether",
        Some("structure minecraft:fortress"),
    )
    .at([0, 90, 24], [180, 45]),
    step(
        "bastion",
        "the_nether",
        Some("structure minecraft:bastion_remnant"),
    )
    .at([0, 90, 24], [180, 45]),
    step("end-island", "the_end", None).at([0, 100, 100], [180, 25]),
    step(
        "end-highlands",
        "the_end",
        Some("biome minecraft:end_highlands"),
    )
    .at([0, 100, 48], [180, 30]),
    step("end-city", "the_end", Some("structure minecraft:end_city")).at([0, 120, 64], [180, 20]),
];

/// The steps of the names, all of them without names.
pub(super) fn steps(only: &[String]) -> Result<Vec<&'static Step>> {
    let known = |name: &String| STEPS.iter().any(|s| s.name == name);
    let unknown = only.iter().find(|name| !known(name));
    ensure!(unknown.is_none(), "no step is named {unknown:?}");
    let wanted = |s: &&Step| only.is_empty() || only.iter().any(|name| name == s.name);
    Ok(STEPS.iter().filter(wanted).collect())
}

/// Puts the camera where the step looks from.
pub(super) fn visit(instance: &mut Instance, step: &Step) -> Result<()> {
    let [x, z] = match step.find {
        Some(what) => instance.locate(step.dimension, what)?,
        None => [0, 0],
    };
    if let Some(time) = step.time {
        instance.ask(&format!("time set {time}"))?;
    }
    let [east, y, south] = step.from;
    let [yaw, pitch] = step.look;
    let to = format!("{} {y} {} {yaw} {pitch}", x + east, z + south);
    instance.teleport(step.dimension, &to)?;
    // The Nether has no sky: without night vision its pictures show nothing. The other
    // dimensions keep their own light, which the check is there to show.
    instance.night_vision(step.dimension == "the_nether")
}

#[cfg(test)]
mod tests {
    use super::{STEPS, steps};

    #[test]
    fn every_dimension_is_visited_and_a_step_can_be_picked() {
        for dimension in ["overworld", "the_nether", "the_end"] {
            assert!(STEPS.iter().any(|s| s.dimension == dimension));
        }
        assert!(steps(&["village".to_owned()]).is_ok_and(|s| s.len() == 1));
        assert!(steps(&["nowhere".to_owned()]).is_err());
    }
}
