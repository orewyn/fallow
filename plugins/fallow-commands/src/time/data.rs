//! The dimension types and timelines of the data: those of data packs win over vanilla's.

use alloc::collections::BTreeMap;
use alloc::format;
use core::cmp::Ordering;

use orewyn::prelude::*;
use orewyn::{data_packs, vanilla_data};
use serde::Deserialize;

use super::argument::identifier;

#[derive(Deserialize)]
struct DimensionType {
    default_clock: Option<String>,
}

#[derive(Deserialize)]
struct Timeline {
    clock: String,
    period_ticks: Option<u64>,
    #[serde(default)]
    time_markers: BTreeMap<String, Ticks>,
}

/// The ticks of a time marker, alone or beside whether the command suggests it.
#[derive(Deserialize, Clone, Copy)]
#[serde(untagged)]
enum Ticks {
    Alone(u64),
    Shown { ticks: u64 },
}

/// A time marker with the period of its timeline.
#[derive(Clone, Copy)]
pub(super) struct Marker {
    ticks: u64,
    period: Option<u64>,
}

impl Marker {
    /// Where a clock at `now` goes to reach the marker: `None` when it is there.
    pub(super) fn next(self, now: u64) -> Option<u64> {
        let Some(period) = self.period.filter(|p| *p > 0) else {
            return (self.ticks != now).then_some(self.ticks);
        };
        let past = now % period;
        match self.ticks.cmp(&past) {
            Ordering::Equal => None,
            Ordering::Greater => Some(now + (self.ticks - past)),
            Ordering::Less => Some(now + (period - past) + self.ticks),
        }
    }
}

/// The file of the entry `id` of `registry`, if the data has it.
fn read(registry: &str, id: &str) -> Result<Option<Vec<u8>>, Error> {
    let Some((namespace, path)) = id.split_once(':') else {
        return Ok(None);
    };
    let file = format!("data/{namespace}/{registry}/{path}.json");
    if let Some(bytes) = data_packs::read(&file)? {
        return Ok(Some(bytes));
    }
    Ok(vanilla_data::read(&file).ok())
}

fn parse<T: serde::de::DeserializeOwned>(id: &str, bytes: &[u8]) -> Result<T, Error> {
    serde_json::from_slice(bytes).map_err(|e| Error::from(format!("{id}: {e}")))
}

/// The clock of the dimension type `id`. A type that no file has, such as one that a plugin
/// registered, runs on the overworld's, as its world does.
pub(super) fn default_clock(id: &str) -> Result<Option<String>, Error> {
    let Some(file) = read("dimension_type", id)? else {
        return Ok(Some(super::OVERWORLD.into()));
    };
    let kind: DimensionType = parse(id, &file)?;
    Ok(kind.default_clock.as_deref().map(identifier))
}

/// The ID of the timeline `id` of the clock `clock`, and its period.
pub(super) fn period(id: &str, clock: &str) -> Result<(String, Option<u64>), Error> {
    let id = identifier(id);
    let Some(file) = read("timeline", &id)? else {
        let why = format!("Can't find element '{id}' of type 'minecraft:timeline'");
        return Err(Error::from(why));
    };
    let timeline: Timeline = parse(&id, &file)?;
    if identifier(&timeline.clock) != clock {
        let why = format!("Timeline {id} is not valid for clock {clock}");
        return Err(Error::from(why));
    }
    Ok((id, timeline.period_ticks.filter(|p| *p > 0)))
}

/// The IDs of every timeline.
fn timelines() -> Result<Vec<String>, Error> {
    let mut namespaces = data_packs::list("data")?;
    namespaces.push("minecraft/".into());
    let mut ids = Vec::new();
    for namespace in namespaces.iter().filter_map(|n| n.strip_suffix('/')) {
        let folder = format!("data/{namespace}/timeline");
        let mut names = data_packs::list(&folder)?;
        if namespace == "minecraft" {
            names.extend(vanilla_data::list(&folder)?);
        }
        let found = names.iter().filter_map(|n| n.strip_suffix(".json"));
        ids.extend(found.map(|name| format!("{namespace}:{name}")));
    }
    ids.sort();
    ids.dedup();
    Ok(ids)
}

/// The time marker `id` of the clock `clock`, from its timelines.
pub(super) fn marker(id: &str, clock: &str) -> Result<Option<Marker>, Error> {
    for name in timelines()? {
        let Some(file) = read("timeline", &name)? else {
            continue;
        };
        let timeline: Timeline = parse(&name, &file)?;
        if identifier(&timeline.clock) != clock {
            continue;
        }
        let found = timeline.time_markers.iter();
        let found = found.into_iter().find(|(m, _)| identifier(m) == id);
        if let Some((_, &ticks)) = found {
            let (Ticks::Alone(ticks) | Ticks::Shown { ticks }) = ticks;
            return Ok(Some(Marker {
                ticks,
                period: timeline.period_ticks,
            }));
        }
    }
    Ok(None)
}
