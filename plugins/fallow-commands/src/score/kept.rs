//! What the world keeps of each objective: what it counts and its display name, which the
//! instance does not give back to a plugin.

use alloc::collections::BTreeMap;

use orewyn::prelude::*;

use super::ScoreStore;
use super::criteria::Criterion;
use crate::kept::kept_world;

const KEY: &str = "fallow:commands/scoreboard/objectives";

/// What the plugin keeps of one objective.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Meta {
    /// The name of the criterion, empty for `dummy` and `trigger`.
    pub(super) criterion: String,
    /// The display name as a text component, empty for the objective's name.
    pub(super) title: String,
}

fn read(value: &DataValue) -> BTreeMap<String, Meta> {
    let DataValue::Group(of) = value else {
        return BTreeMap::new();
    };
    let text = |value: Option<&DataValue>| match value {
        Some(DataValue::Text(text)) => text.clone(),
        _ => String::new(),
    };
    of.iter()
        .filter_map(|(name, value)| {
            let DataValue::Group(of) = value else {
                return None;
            };
            let meta = Meta {
                criterion: text(of.get("criterion")),
                title: text(of.get("title")),
            };
            Some((name.clone(), meta))
        })
        .collect()
}

fn write(all: &BTreeMap<String, Meta>) -> DataValue {
    let group = |meta: &Meta| {
        DataValue::Group(BTreeMap::from([
            (
                String::from("criterion"),
                DataValue::Text(meta.criterion.clone()),
            ),
            (String::from("title"), DataValue::Text(meta.title.clone())),
        ]))
    };
    let all = all.iter().map(|(name, meta)| (name.clone(), group(meta)));
    DataValue::Group(all.collect())
}

impl ScoreStore {
    fn world(ctx: &mut Ctx) -> Result<WorldHandle, Error> {
        Ok(kept_world(ctx, "What objectives count")?.1)
    }

    /// What the world keeps of every objective. Without that world it keeps nothing.
    pub(super) fn meta(&mut self, ctx: &mut Ctx) -> &BTreeMap<String, Meta> {
        if self.meta.is_none() {
            let kept = Self::world(ctx).and_then(|world| Ok(ctx.world_data(world)?.get(KEY)));
            if let Ok(kept) = kept {
                self.meta = Some(kept.as_ref().map(read).unwrap_or_default());
            }
        }
        self.meta.as_ref().unwrap_or(&self.nothing)
    }

    /// Keeps `meta` for the objective `name`, or forgets it for `None`.
    pub(super) fn keep(
        &mut self,
        ctx: &mut Ctx,
        name: &str,
        meta: Option<Meta>,
    ) -> Result<(), Error> {
        let mut all = self.meta(ctx).clone();
        let changed = match meta.filter(|m| *m != Meta::default()) {
            Some(meta) => all.insert(String::from(name), meta.clone()) != Some(meta),
            None => all.remove(name).is_some(),
        };
        if !changed {
            return Ok(());
        }
        let world = Self::world(ctx)?;
        ctx.set_world_data(world, KEY, write(&all))?;
        self.meta = Some(all);
        Ok(())
    }

    /// What the objective `name` counts.
    pub(super) fn criterion(&mut self, ctx: &mut Ctx, name: &str) -> Criterion {
        let meta = self.meta(ctx).get(name);
        meta.and_then(|m| Criterion::parse(&m.criterion).ok())
            .unwrap_or(Criterion::Dummy)
    }

    /// The display name of the objective `name`, whose plain text the instance says is
    /// `plain`: the kept component while it still says that.
    pub(super) fn title(&mut self, ctx: &mut Ctx, name: &str, plain: &str) -> Text {
        let kept = self.meta(ctx).get(name).map(|m| m.title.clone());
        kept.filter(|title| !title.is_empty())
            .and_then(|title| ctx.parse_text(&title).ok())
            .filter(|title| title.plain_text() == plain)
            .unwrap_or_else(|| Text::plain(plain))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_kept_reads_back() {
        let meta = Meta {
            criterion: String::from("health"),
            title: String::from("\"HP\""),
        };
        let all = BTreeMap::from([(String::from("hp"), meta)]);
        assert_eq!(read(&write(&all)), all);
    }
}
