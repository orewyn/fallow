//! What several commands share.

use alloc::format;

use orewyn::prelude::*;

/// The ID in the namespace `minecraft` when it names none.
pub(crate) fn full_id(id: &str) -> String {
    if id.contains(':') {
        String::from(id)
    } else {
        format!("minecraft:{id}")
    }
}

/// Vanilla's refusal of a change that changes nothing.
pub(crate) fn unchanged(why: &str) -> Error {
    Error::from(format!("Nothing changed. {why}"))
}

/// Sets `field` to `to`, or fails as vanilla does when it is that already.
pub(crate) fn set_or_refuse<T: PartialEq>(field: &mut T, to: T, why: &str) -> Result<(), Error> {
    if *field == to {
        return Err(unchanged(why));
    }
    *field = to;
    Ok(())
}
