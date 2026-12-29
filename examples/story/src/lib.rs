//! A plugin that takes the story tree of `fallow-advancements` and no other tab.
//! Turn `vanilla:advancements` off, else Orewyn refuses vanilla's names.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use orewyn::prelude::*;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
pub struct Story;

#[orewyn::handlers]
impl Story {
    #[orewyn::react("orewyn:advancement/load")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn load(&mut self, ctx: &mut Ctx, _: &Reaction<'_, AdvancementLoad>) {
        let story = |name: &str| name.starts_with("story/");
        if let Err(why) = fallow_advancements::add_vanilla(ctx, story) {
            ctx.warn(alloc::format!("the story is not added: {why}"));
        }
    }
}
