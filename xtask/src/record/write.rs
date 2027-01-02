//! A recording as text: one line for each step, so that a change reads well.

use serde_json::{Value, json};

use super::containers::Held;
use super::play::{Blocks, Played, Seen};

pub(super) fn recording(version: &str, command: &str, played: &Played) -> String {
    let steps: Vec<String> = played
        .steps
        .iter()
        .map(|step| {
            let step = match step {
                Seen::Changes(changes) => blocks(changes),
                Seen::Answer(met) => json!({ "answer": met }),
                Seen::Outcomes(all) => {
                    json!({ "outcomes": all.iter().map(blocks).collect::<Vec<_>>() })
                }
            };
            format!(" {step}")
        })
        .collect();
    let items: Vec<String> = played.items.iter().map(|step| stacks(step)).collect();
    let items = if items.is_empty() {
        String::new()
    } else {
        format!(",\n\"items\": [\n{}\n]", items.join(",\n"))
    };
    let looks_seen = if played.player.is_empty() {
        String::new()
    } else {
        let looks: Vec<String> = played.player.iter().map(|l| format!(" {l}")).collect();
        format!(",\n\"player\": [\n{}\n]", looks.join(",\n"))
    };
    let effects = played.effects.as_ref();
    let effects = effects.map_or_else(String::new, |e| format!(",\n\"effects\": {}", json!(e)));
    format!(
        "{{\n\"version\": {},\n\"command\": {},\n\"area\": {},\n\"steps\": [\n{}\n]{items}{looks_seen}{effects}\n}}\n",
        json!(version),
        json!(command),
        json!(played.area),
        steps.join(",\n")
    )
}

fn stacks(held: &[Held]) -> String {
    let stacks: Value = held
        .iter()
        .map(|([x, y, z], slot, item, count)| json!([x, y, z, slot, item, count]))
        .collect();
    format!(" {stacks}")
}

fn blocks(blocks: &Blocks) -> Value {
    blocks
        .iter()
        .map(|([x, y, z], state)| json!([x, y, z, state]))
        .collect()
}
