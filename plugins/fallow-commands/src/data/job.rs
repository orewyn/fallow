//! One `/data` command, from the reads that it waits for to its answer.

use crate::common::unchanged;
use orewyn::nbt_data::{Compound, DataTarget, Tag, TagEdit};
use orewyn::prelude::*;

use super::change::{self, DataEdit, DataFrom};
use super::read::get;
use super::spot::{DataSpot, write_block};

/// What a `/data` command does with its target.
#[derive(Debug, Clone)]
pub enum DataAction {
    /// `get`.
    Get {
        /// Only the one tag at this path.
        path: Option<String>,
        /// The number at the path times this.
        scale: Option<f64>,
    },
    /// `merge`: this compound goes into the data.
    Merge(Tag),
    /// `remove`: what this path selects goes.
    Remove(String),
    /// `modify`.
    Modify {
        /// The target path.
        path: String,
        /// How the tags at it change.
        edit: DataEdit,
        /// Where the values come from.
        from: DataFrom<DataSpot>,
    },
}

/// What a command did.
#[derive(Debug)]
pub struct DataDone {
    /// What `execute store` reads.
    pub result: i32,
    /// Vanilla's answer.
    pub said: Text,
    /// Whether data changed, which vanilla tells the other operators.
    pub changed: bool,
}

/// One command: its target and what it does.
#[derive(Debug)]
pub struct DataJob {
    pub(super) target: DataSpot,
    pub(super) action: DataAction,
}

impl DataJob {
    /// A command on `target`.
    ///
    /// # Errors
    ///
    /// When it would change a player, with vanilla's message.
    pub fn new(target: DataSpot, action: DataAction) -> Result<Self, Error> {
        if !matches!(action, DataAction::Get { .. }) {
            target.check_change()?;
        }
        Ok(Self { target, action })
    }

    /// The source of `from` and `string`.
    pub(super) fn source(&self) -> Option<&DataSpot> {
        match &self.action {
            DataAction::Modify {
                from: DataFrom::Data { source, .. },
                ..
            } => Some(source),
            _ => None,
        }
    }

    /// Whether the command changes its target.
    pub(super) fn writes(&self) -> bool {
        !matches!(self.action, DataAction::Get { .. })
    }

    /// Does the command with the data of its target and source. Also answers the data of a
    /// block that it changed.
    pub(super) fn run(
        &self,
        ctx: &mut Ctx,
        mut data: Compound,
        source: Option<Compound>,
    ) -> Result<(DataDone, Option<Compound>), Error> {
        let before = data.clone();
        let (count, value) = match &self.action {
            DataAction::Get { path, scale } => {
                let done = get(ctx, &self.target, data, path.as_deref(), *scale)?;
                return Ok((done, None));
            }
            DataAction::Merge(value) => {
                let count = change::apply(ctx, &mut data, "", TagEdit::Merge(value))?;
                (count.min(1), None)
            }
            DataAction::Remove(path) => {
                let count = change::apply(ctx, &mut data, path, TagEdit::Remove)?;
                (count, None)
            }
            DataAction::Modify { path, edit, from } => {
                let values = match from {
                    DataFrom::Value(value) => Vec::from([value.clone()]),
                    DataFrom::Data { path, string, .. } => {
                        let source = source.unwrap_or_default();
                        change::values(ctx, source, path.as_deref(), *string)?
                    }
                };
                change::modify(ctx, &mut data, path, *edit, &values)?
            }
        };
        if count == 0 {
            return Err(unchanged(
                "The specified properties already have these values",
            ));
        }
        let block = match &self.target {
            DataSpot::Block(world, at) => {
                write_block(ctx, *world, *at, &data)?;
                Some(data)
            }
            spot => {
                if let Some(target) = spot.target() {
                    self.write(ctx, target, value, &before, &data)?;
                }
                None
            }
        };
        let done = DataDone {
            result: i32::try_from(count).unwrap_or(i32::MAX),
            said: Text::plain(self.target.modified(ctx)?),
            changed: true,
        };
        Ok((done, block))
    }

    /// Changes an entity or a storage. The instance runs the path again, on the data as it
    /// is then. It has no call that inserts, so an insert writes the keys that changed.
    fn write(
        &self,
        ctx: &mut Ctx,
        target: DataTarget<'_>,
        value: Option<Tag>,
        before: &Compound,
        after: &Compound,
    ) -> Result<(), Error> {
        match (&self.action, value) {
            (DataAction::Merge(value), _) => ctx.merge_data_tag(target, "", value.clone()),
            (DataAction::Remove(path), _) => ctx.remove_data(target, path),
            (DataAction::Modify { path, edit, .. }, Some(value)) => match edit {
                DataEdit::Merge => ctx.merge_data_tag(target, path, value),
                _ => ctx.set_data(target, path, value),
            },
            _ => {
                for (key, value) in after {
                    if before.get(key) != Some(value) {
                        ctx.set_data(target, &quoted(key), value.clone())?;
                    }
                }
                Ok(())
            }
        }
    }
}

/// A key as a path that names it.
fn quoted(key: &str) -> String {
    let escaped = key.replace('\\', "\\\\").replace('"', "\\\"");
    alloc::format!("\"{escaped}\"")
}
