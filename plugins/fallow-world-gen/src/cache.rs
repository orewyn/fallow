//! The values that the copies of a generator share, so that one copy computes each
//! ([ADR-0014](https://github.com/orewyn/fallow/blob/main/docs/adr/ADR-0014-the-copies-of-the-generator-share-their-chunks.md)).

use alloc::vec::Vec;

/// A cache that every copy of the generator reads and writes, with the meaning of the calls of
/// `orewyn::cache`. A plugin passes that one on; a generator without one keeps its own values.
///
/// A value may be missing at any time, so what a generator makes does not depend on it.
pub trait Cache: Send + Sync {
    /// The value of `key`, if the cache has it.
    fn get(&self, key: &[u8]) -> Option<Vec<u8>>;

    /// Claims `key`. `false`: the value is there, or another copy computes it.
    fn claim(&self, key: &[u8]) -> bool;

    /// Waits for the value of a key that another copy claimed; `None` when it will not come.
    fn wait(&self, key: &[u8]) -> Option<Vec<u8>>;

    /// Keeps `value` for `key` and ends the claim of the key.
    fn put(&self, key: &[u8], value: &[u8]);
}

/// A value that goes through a [`Cache`] as bytes.
pub(crate) trait Shareable: Sized {
    fn to_bytes(&self) -> Vec<u8>;

    /// `None` when the bytes do not read.
    fn from_bytes(bytes: &[u8]) -> Option<Self>;
}
