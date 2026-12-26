//! A recording as text: one line for each step, so that a change reads well.

use serde_json::{Value, json};

use super::play::{Blocks, Played, Seen};

pub(super) fn recording(version: &str, command: &str, played: &Played) -> String {
    let steps: Vec<String> = played
        .steps
        .iter()
        .map(|step| {
            let step = match step {
                Seen::Changes(changes) => blocks(changes),
                Seen::Outcomes(all) => {
                    json!({ "outcomes": all.iter().map(blocks).collect::<Vec<_>>() })
                }
            };
            format!(" {step}")
        })
        .collect();
    format!(
        "{{\n\"version\": {},\n\"command\": {},\n\"area\": {},\n\"steps\": [\n{}\n]\n}}\n",
        json!(version),
        json!(command),
        json!(played.area),
        steps.join(",\n")
    )
}

fn blocks(blocks: &Blocks) -> Value {
    blocks
        .iter()
        .map(|([x, y, z], state)| json!([x, y, z, state]))
        .collect()
}
