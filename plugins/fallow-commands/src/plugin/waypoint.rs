//! `/waypoint`.

use fallow_commands::{WaypointChange, change_waypoint, list_waypoints};
use orewyn::prelude::*;

/// `/waypoint`.
#[orewyn::plugin(id = "fallow:commands/waypoint")]
pub(crate) struct WaypointCommand;

#[orewyn::handlers(id = "fallow:commands/waypoint")]
impl WaypointCommand {
    /// Lists the waypoints of the locator bar
    #[orewyn::command("waypoint list", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn list(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<Text, Error> {
        list_waypoints(ctx, cmd.world())
    }

    /// Colours a waypoint
    #[orewyn::command(
        "waypoint modify <waypoint:player> color \
         <color:black|dark_blue|dark_green|dark_aqua|dark_red|dark_purple|gold|gray|dark_gray\
         |blue|green|aqua|red|light_purple|yellow|white>",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn color(
        &mut self,
        ctx: &mut Ctx,
        _cmd: &Command,
        who: PlayerHandle,
        color: &str,
    ) -> Result<Text, Error> {
        change_waypoint(ctx, who, WaypointChange::Color(color))
    }

    /// Colours a waypoint
    #[orewyn::command("waypoint modify <waypoint:player> color hex <hex:word>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn hex(
        &mut self,
        ctx: &mut Ctx,
        _cmd: &Command,
        who: PlayerHandle,
        hex: &str,
    ) -> Result<Text, Error> {
        change_waypoint(ctx, who, WaypointChange::Hex(hex))
    }

    /// Takes the colour of a waypoint away
    #[orewyn::command("waypoint modify <waypoint:player> color reset", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn reset_color(
        &mut self,
        ctx: &mut Ctx,
        _cmd: &Command,
        who: PlayerHandle,
    ) -> Result<Text, Error> {
        change_waypoint(ctx, who, WaypointChange::ResetColor)
    }

    /// Sets the style of a waypoint
    #[orewyn::command("waypoint modify <waypoint:player> style set <style:id>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn style(
        &mut self,
        ctx: &mut Ctx,
        _cmd: &Command,
        who: PlayerHandle,
        style: &str,
    ) -> Result<Text, Error> {
        change_waypoint(ctx, who, WaypointChange::Style(style))
    }

    /// Takes the style of a waypoint away
    #[orewyn::command("waypoint modify <waypoint:player> style reset", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn reset_style(
        &mut self,
        ctx: &mut Ctx,
        _cmd: &Command,
        who: PlayerHandle,
    ) -> Result<Text, Error> {
        change_waypoint(ctx, who, WaypointChange::ResetStyle)
    }
}
