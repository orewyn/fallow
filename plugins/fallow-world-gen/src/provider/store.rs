//! Values kept by position: in this copy, and in the cache that all copies share.

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use super::Key3;
use super::memo::{Memo, State};
use crate::cache::{Cache, Shareable};

/// The cache, and the start of the keys of one world: everything a value depends on but its
/// position.
pub(super) type Share = Option<(Arc<dyn Cache>, [u8; 32])>;

/// One kind of value.
pub(super) struct Store<V> {
    /// Tells the keys of the kinds apart.
    kind: u8,
    local: Memo<Key3, V>,
}

impl<V: Shareable> Store<V> {
    pub(super) fn new(kind: u8, most: usize) -> Self {
        Self {
            kind,
            local: Memo::new(most),
        }
    }

    /// How many values this copy has made or fetched.
    pub(super) fn made(&self) -> u64 {
        self.local.made()
    }

    fn key(&self, prefix: &[u8; 32], (_, _, (x, z)): Key3) -> [u8; 41] {
        let mut key = [self.kind; 41];
        key[..32].copy_from_slice(prefix);
        key[33..37].copy_from_slice(&x.to_le_bytes());
        key[37..].copy_from_slice(&z.to_le_bytes());
        key
    }

    /// Where the value stands in this copy, after taking it from the cache if it is there.
    pub(super) fn state(&self, share: &Share, at: Key3) -> State {
        let state = self.local.state(&at);
        if state == State::Missing
            && let Some((cache, prefix)) = share
            && let Some(value) = cache
                .get(&self.key(prefix, at))
                .and_then(|bytes| V::from_bytes(&bytes))
        {
            self.local.insert(at, value);
            return State::Made;
        }
        state
    }

    /// `false` when another copy makes the value now, or has made it; otherwise the next
    /// [`Self::get_or_make`] makes it, and other copies wait for it.
    pub(super) fn claim(&self, share: &Share, at: Key3) -> bool {
        match share {
            Some((cache, prefix)) => cache.claim(&self.key(prefix, at)),
            None => true,
        }
    }

    /// The value at `at`: kept, from the cache, from the copy that makes it now, or else from
    /// `make`, under the rules of [`Memo::get_or_make`].
    ///
    /// # Errors
    /// What `make` returned.
    pub(super) fn get_or_make(
        &self,
        share: &Share,
        at: Key3,
        make: impl FnOnce() -> Result<V, String>,
    ) -> Result<Arc<V>, String> {
        self.local.get_or_make(at, || {
            let Some((cache, prefix)) = share else {
                return make();
            };
            let key = self.key(prefix, at);
            let read = |bytes: Option<Vec<u8>>| V::from_bytes(&bytes?);
            if let Some(value) = read(cache.get(&key)) {
                return Ok(value);
            }
            if !cache.claim(&key)
                && let Some(value) = read(cache.wait(&key))
            {
                return Ok(value);
            }
            let value = make()?;
            cache.put(&key, &value.to_bytes());
            Ok(value)
        })
    }
}
