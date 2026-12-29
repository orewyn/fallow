//! The arguments of `/data` as a job.

use fallow_commands::{DataAction, DataEdit, DataFrom, DataJob, DataSlice, DataSpot, storage_id};
use orewyn::cmd::Entity;
use orewyn::prelude::*;

/// One block, entity or storage of a command.
pub(super) struct Args(DataSpot);

impl Args {
    pub(super) fn block(ctx: &mut Ctx, cmd: &Command, at: BlockPos) -> Result<Self, Error> {
        Ok(Self(DataSpot::Block(ctx.world(cmd.world())?, at)))
    }

    pub(super) fn entity(entity: Entity) -> Self {
        Self(DataSpot::Entity(entity))
    }

    pub(super) fn storage(id: &str) -> Self {
        Self(DataSpot::Storage(storage_id(id)))
    }

    pub(super) fn get(self, path: Option<&str>, scale: Option<f64>) -> Result<DataJob, Error> {
        let path = path.map(String::from);
        DataJob::new(self.0, DataAction::Get { path, scale })
    }

    pub(super) fn merge(self, ctx: &mut Ctx, nbt: &str) -> Result<DataJob, Error> {
        DataJob::new(self.0, DataAction::Merge(ctx.parse_snbt(nbt)?))
    }

    pub(super) fn remove(self, path: &str) -> Result<DataJob, Error> {
        DataJob::new(self.0, DataAction::Remove(path.into()))
    }

    pub(super) fn modify(
        self,
        path: &str,
        edit: DataEdit,
        from: DataFrom<DataSpot>,
    ) -> Result<DataJob, Error> {
        let path = path.into();
        DataJob::new(self.0, DataAction::Modify { path, edit, from })
    }
}

/// The change that the choice `<op:...>` names.
pub(super) fn edit(op: &str) -> DataEdit {
    match op {
        "append" => DataEdit::Append,
        "prepend" => DataEdit::Prepend,
        "merge" => DataEdit::Merge,
        _ => DataEdit::Set,
    }
}

/// `value <new>`.
pub(super) fn value(ctx: &mut Ctx, new: &str) -> Result<DataFrom<DataSpot>, Error> {
    Ok(DataFrom::Value(ctx.parse_snbt(new)?))
}

/// `from` or `string`, and a source. Only `string` takes a start and an end.
pub(super) fn from(
    how: &str,
    source: Args,
    path: Option<&str>,
    start: Option<i64>,
    end: Option<i64>,
) -> Result<DataFrom<DataSpot>, Error> {
    if how != "string" && start.is_some() {
        return Err(Error::new("Incorrect argument for command"));
    }
    let index = |i: i64| i32::try_from(i).map_err(|_| Error::new("Integer is too large"));
    let string = (how == "string")
        .then(|| {
            Ok::<_, Error>(DataSlice {
                start: start.map(index).transpose()?,
                end: end.map(index).transpose()?,
            })
        })
        .transpose()?;
    Ok(DataFrom::Data {
        source: source.0,
        path: path.map(String::from),
        string,
    })
}
