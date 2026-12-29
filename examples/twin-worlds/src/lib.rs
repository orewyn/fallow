//! A plugin that says where the portals of `orewyn:world`, `orewyn:nether` and `orewyn:end`
//! lead, for worlds that the config does not link. It links nothing of Fallow: it decides
//! `orewyn:player/portal`, and `fallow:portals` takes the player to the world it names.
#![no_std]
#![forbid(unsafe_code)]

use orewyn::prelude::*;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct TwinWorlds;

#[orewyn::handlers]
#[expect(clippy::unused_self, reason = "a handler is a method of its plugin")]
impl TwinWorlds {
    #[orewyn::on("orewyn:player/portal")]
    fn lead(&mut self, ctx: &mut Ctx, event: &PlayerPortal) -> Decisions<PlayerPortal> {
        if !event.to.is_empty() {
            return Decisions::new();
        }
        let from = ctx
            .world_of(event.player)
            .and_then(|world| ctx.dimension(world));
        let to = match (event.portal, from.as_deref()) {
            (PortalKind::Nether, Ok("minecraft:the_nether"))
            | (PortalKind::End, Ok("minecraft:the_end")) => "orewyn:world",
            (PortalKind::Nether, Ok(_)) => "orewyn:nether",
            (PortalKind::End, Ok(_)) => "orewyn:end",
            _ => return Decisions::new(),
        };
        Decisions::new().set_target(to)
    }
}
