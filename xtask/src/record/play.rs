//! One case in the running server. Positions of a case are relative to [`ORIGIN`], and what
//! lies under it is stone.

use std::collections::BTreeMap;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use super::region::{Defaults, World};
use super::server::Server;

/// Where the origin of a case is in the world. The tests play the case at the same place.
const ORIGIN: [i32; 3] = [0, 64, 0];
/// The most tries of one random tick that are recorded.
const TRIES: u64 = 40;

pub(super) type Pos = [i32; 3];
pub(super) type Blocks = Vec<(Pos, String)>;

/// What vanilla did in a step.
pub(super) enum Seen {
    Changes(Blocks),
    Outcomes(Vec<Blocks>),
}

/// A recorded case: the corners of the area that was watched, and each step.
pub(super) struct Played {
    pub(super) area: [Pos; 2],
    pub(super) steps: Vec<Seen>,
    /// What the containers held after each step: position, slot, item and count.
    pub(super) items: Vec<Vec<Held>>,
}

/// A stack in a container.
pub(super) type Held = (Pos, i64, String, i64);

/// The server and what reading its world needs.
struct Run<'a> {
    server: &'a mut Server,
    defaults: &'a Defaults,
}

pub(super) fn play(server: &mut Server, defaults: &Defaults, case: &Value) -> Result<Played> {
    let blocks = list(case, "blocks")?;
    let steps = list(case, "steps")?;
    let area = area(blocks, steps)?;
    let [low, high] = area.map(world);
    for command in [
        "tick freeze".to_owned(),
        "gamerule random_tick_speed 0".to_owned(),
        format!(
            "forceload add {} {} {} {}",
            low[0], low[2], high[0], high[2]
        ),
    ] {
        server.run(&command)?;
    }
    server.step(5)?;
    fill(server, low, [high[0], ORIGIN[1] - 1, high[2]], "stone")?;
    fill(server, [low[0], ORIGIN[1], low[2]], high, "air")?;
    for block in blocks {
        set(server, position(block, "at")?, text(block, "state")?)?;
    }
    let mut run = Run { server, defaults };
    let mut now = read(&mut run, area)?;
    let containers = optional_positions(case, "containers")?;
    let mut seen = Vec::new();
    let mut items = Vec::new();
    for step in steps {
        seen.push(if text(step, "do")? == "random" {
            Seen::Outcomes(tries(&mut run, step, area, &now)?)
        } else {
            act(run.server, step)?;
            let after = read(&mut run, area)?;
            let changes = changes(&now, &after);
            now = after;
            Seen::Changes(changes)
        });
        if !containers.is_empty() {
            items.push(held(&mut run, &containers)?);
        }
    }
    Ok(Played {
        area,
        steps: seen,
        items,
    })
}

fn optional_positions(case: &Value, key: &str) -> Result<Vec<Pos>> {
    let Some(list) = case.get(key) else {
        return Ok(Vec::new());
    };
    Ok(serde_json::from_value(list.clone())?)
}

fn held(run: &mut Run<'_>, containers: &[Pos]) -> Result<Vec<Held>> {
    let mut saved = World::new(run.server.saved()?, run.defaults);
    let mut held = Vec::new();
    for &at in containers {
        for (slot, item, count) in saved.items(world(at))? {
            held.push((at, slot, item, count));
        }
    }
    Ok(held)
}

/// The corners of what a case names, two blocks wider, down to the floor.
fn area(blocks: &[Value], steps: &[Value]) -> Result<[Pos; 2]> {
    let mut named = Vec::new();
    for block in blocks {
        named.push(position(block, "at")?);
    }
    for step in steps {
        named.extend(
            ["at", "against"]
                .iter()
                .filter_map(|k| position(step, k).ok()),
        );
    }
    let mut low = *named.first().context("a case names no position")?;
    let mut high = low;
    for at in named {
        low = [0, 1, 2].map(|i| low[i].min(at[i]));
        high = [0, 1, 2].map(|i| high[i].max(at[i]));
    }
    Ok([
        [low[0] - 2, -1, low[2] - 2],
        [high[0] + 2, high[1] + 2, high[2] + 2],
    ])
}

fn act(server: &mut Server, step: &Value) -> Result<()> {
    match text(step, "do")? {
        "step" => server.step(step["ticks"].as_u64().context("no ticks")?),
        "break" => {
            let [x, y, z] = world(position(step, "at")?);
            server.run(&format!("setblock {x} {y} {z} air destroy"))
        }
        "use" => use_item(server, step),
        other => bail!("the recorder does not know the step {other}"),
    }
}

/// A use on a face of a block, without a player: bone meal comes from a dispenser, and a block
/// is set at the face.
fn use_item(server: &mut Server, step: &Value) -> Result<()> {
    let against = position(step, "against")?;
    let face = text(step, "face")?;
    let item = text(step, "item")?;
    if item != "minecraft:bone_meal" {
        let offset = match face {
            "up" => [0, 1, 0],
            "down" => [0, -1, 0],
            "north" => [0, 0, -1],
            "south" => [0, 0, 1],
            "west" => [-1, 0, 0],
            "east" => [1, 0, 0],
            other => bail!("no face {other}"),
        };
        let [x, y, z] = world([0, 1, 2].map(|i| against[i] + offset[i]));
        return server.run(&format!("setblock {x} {y} {z} {item}"));
    }
    let [x, y, z] = world(against);
    // Beside the block, and powered from above, so that neither replaces what the case placed.
    let (dispenser, power) = (x - 1, y + 1);
    server.run(&format!(
        "setblock {dispenser} {y} {z} dispenser[facing=east]\
         {{Items:[{{Slot:0b,id:\"{item}\",count:1}}]}} strict"
    ))?;
    server.run(&format!("setblock {dispenser} {power} {z} redstone_block"))?;
    server.step(8)?;
    for y in [power, y] {
        server.run(&format!("setblock {dispenser} {y} {z} air strict"))?;
    }
    Ok(())
}

/// What a few ticks with many random ticks each change, over many tries from the same start.
fn tries(
    run: &mut Run<'_>,
    step: &Value,
    area: [Pos; 2],
    start: &BTreeMap<Pos, String>,
) -> Result<Vec<Blocks>> {
    let mut outcomes = Vec::new();
    for _ in 0..step["times"].as_u64().context("no times")?.min(TRIES) {
        run.server.run("gamerule random_tick_speed 4096")?;
        run.server.step(1)?;
        run.server.run("gamerule random_tick_speed 0")?;
        let after = read(run, area)?;
        let changes = changes(start, &after);
        for (at, _) in &changes {
            let was = start.get(at).context("a change outside the area")?;
            set(run.server, *at, was)?;
        }
        if !outcomes.contains(&changes) {
            outcomes.push(changes);
        }
    }
    outcomes.sort();
    Ok(outcomes)
}

fn read(run: &mut Run<'_>, [low, high]: [Pos; 2]) -> Result<BTreeMap<Pos, String>> {
    let mut saved = World::new(run.server.saved()?, run.defaults);
    let mut blocks = BTreeMap::new();
    for x in low[0]..=high[0] {
        for y in low[1]..=high[1] {
            for z in low[2]..=high[2] {
                blocks.insert([x, y, z], saved.state(world([x, y, z]))?);
            }
        }
    }
    Ok(blocks)
}

fn changes(before: &BTreeMap<Pos, String>, after: &BTreeMap<Pos, String>) -> Blocks {
    after
        .iter()
        .filter(|(at, state)| before.get(*at) != Some(*state))
        .map(|(at, state)| (*at, state.clone()))
        .collect()
}

fn set(server: &mut Server, at: Pos, state: &str) -> Result<()> {
    let [x, y, z] = world(at);
    server.run(&format!("setblock {x} {y} {z} {state} strict"))
}

fn fill(server: &mut Server, low: Pos, high: Pos, block: &str) -> Result<()> {
    let corners = [low, high].map(|[x, y, z]| format!("{x} {y} {z}"));
    server.run(&format!("fill {} {block} strict", corners.join(" ")))
}

fn world(at: Pos) -> Pos {
    [0, 1, 2].map(|i| at[i] + ORIGIN[i])
}

fn list<'a>(value: &'a Value, key: &str) -> Result<&'a [Value]> {
    let list = value[key].as_array();
    list.map(Vec::as_slice)
        .with_context(|| format!("no list {key}"))
}

fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value[key].as_str().with_context(|| format!("no {key}"))
}

fn position(value: &Value, key: &str) -> Result<Pos> {
    let pos: Vec<i32> = serde_json::from_value(value[key].clone())?;
    pos.try_into()
        .ok()
        .with_context(|| format!("{key} is no position"))
}
