//! The part `fallow-portals`: the plugin `fallow:portals` and vanilla's rules of lighting a
//! Nether portal, keeping it in its frame, travelling through a portal and finding or building
//! its partner, filling an end portal frame with eyes of ender and throwing one towards a
//! stronghold, and finding the exit of a new end gateway.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it. Such a plugin
//! claims the hooks in its own manifest and passes them on:
//!
//! ```ignore
//! #[orewyn::handlers(id = "acme:arena")]
//! impl Arena {
//!     #[orewyn::placed]
//!     fn lit(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, _old: BlockState) {
//!         self.portals.fire_placed(ctx, level, at);
//!     }
//!
//!     // Orewyn sends no player through a portal: this plugin says where a portal leads and sends the
//!     // player there. It runs `seek_travels` on a timer and passes `points_found` on.
//!     #[orewyn::react("orewyn:player/portal")]
//!     fn entered(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerPortal>) {
//!         let e = r.event;
//!         let went = self.portals.travel(ctx, e.player, e.portal, e.block, "acme:hell");
//!         if let Ok(true) = went {
//!             let _ = ctx.every("travels", 1);
//!         }
//!     }
//! }
//! ```
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_portals;

#[cfg(not(feature = "library"))]
mod plugin;

mod eye;
mod flight;
mod frame;
mod gateway;
mod look;
mod rules;
mod throw;
mod travel;

pub use rules::Portals;
