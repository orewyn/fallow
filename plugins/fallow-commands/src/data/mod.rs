//! `/data get`, `merge`, `modify` and `remove`, with vanilla's paths and messages.

mod change;
mod job;
mod queue;
mod read;
mod spot;

pub use change::{DataEdit, DataFrom, DataSlice};
pub use job::{DataAction, DataDone, DataJob};
pub use queue::DataJobs;
pub use spot::{DataSpot, storage_id};
