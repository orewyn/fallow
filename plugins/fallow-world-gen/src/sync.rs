//! The cells and locks of the generator. A plugin has no threads and no `std`, so these stand
//! in for `std::sync` and `std::cell` with the same method names, and stay `Send` and `Sync`.

use spin::{Once, RwLock, RwLockReadGuard, RwLockWriteGuard};

// A panic ends a plugin call with a trap, so no lock is ever poisoned.
pub(crate) use spin::{Lazy as LazyLock, Mutex};

/// A cell that can be shared: many readers or one writer.
#[derive(Debug, Default)]
pub(crate) struct RefCell<T>(RwLock<T>);

impl<T> RefCell<T> {
    pub(crate) const fn new(value: T) -> Self {
        Self(RwLock::new(value))
    }

    pub(crate) fn borrow(&self) -> RwLockReadGuard<'_, T> {
        self.0.read()
    }

    pub(crate) fn borrow_mut(&self) -> RwLockWriteGuard<'_, T> {
        self.0.write()
    }
}

/// `Cell` that can be shared.
#[derive(Debug, Default)]
pub(crate) struct Cell<T>(Mutex<T>);

impl<T: Copy> Cell<T> {
    pub(crate) const fn new(value: T) -> Self {
        Self(Mutex::new(value))
    }

    pub(crate) fn get(&self) -> T {
        *self.0.lock()
    }

    pub(crate) fn set(&self, value: T) {
        *self.0.lock() = value;
    }
}

/// A value that is made once.
#[derive(Debug, Default)]
pub(crate) struct OnceLock<T>(Once<T>);

impl<T> OnceLock<T> {
    pub(crate) const fn new() -> Self {
        Self(Once::new())
    }

    pub(crate) fn get_or_init(&self, make: impl FnOnce() -> T) -> &T {
        self.0.call_once(make)
    }
}
