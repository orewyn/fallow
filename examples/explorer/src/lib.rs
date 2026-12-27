//! A plugin that rewards a player for throwing an eye of ender. It links no part:
//! `fallow:portals` raises `minecraft:used_ender_eye`, and any advancement can ask for it.
#![no_std]
#![forbid(unsafe_code)]

use orewyn::prelude::*;

const ADVANCEMENT: &str = r#"{"display":{"title":"Follow the eye","description":"Throw an eye of ender","icon":{"id":"minecraft:ender_eye"}},
    "criteria":{"thrown":{"trigger":"minecraft:used_ender_eye"}}}"#;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Explorer;

#[orewyn::handlers]
#[expect(clippy::unused_self, reason = "a handler is a method of its plugin")]
impl Explorer {
    #[orewyn::react("orewyn:advancement/load")]
    fn load(&mut self, ctx: &mut Ctx, _: &Reaction<'_, AdvancementLoad>) {
        if let Err(e) = ctx.add_advancement("example:follow_the_eye", ADVANCEMENT) {
            ctx.warn(e.message());
        }
    }
}
