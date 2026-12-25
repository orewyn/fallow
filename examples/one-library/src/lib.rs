//! A plugin that takes one vanilla feature: it links the library of
//! `fallow-growth` and not its plugin, so an instance gets no `fallow:growth`.
//! The library holds no rules yet, so there is nothing to call.
#![no_std]
#![forbid(unsafe_code)]

use fallow_growth as _;

/// The plugin of the example.
#[orewyn::plugin]
struct OneLibrary;

#[orewyn::handlers]
impl OneLibrary {}
