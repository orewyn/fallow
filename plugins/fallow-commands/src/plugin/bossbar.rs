//! `/bossbar`.

use fallow_commands::{BarAnswer, BarQuestion, BarSetting, BarViewer, BossBarStore, uuid_bytes};
use orewyn::cmd::Entity;
use orewyn::prelude::*;

/// `/bossbar`.
#[orewyn::plugin(id = "fallow:commands/bossbar")]
#[derive(Default)]
pub(crate) struct BossBarCommand {
    bars: BossBarStore,
}

/// Everyone who is online, from the query `players`.
fn online(ctx: &Ctx) -> Vec<BarViewer> {
    let Some(query) = ctx.query("players") else {
        return Vec::new();
    };
    query
        .players()
        .zip(query.column::<[u8; 32]>("host:player/profile").iter())
        .filter_map(|(player, profile)| {
            let uuid = profile.first_chunk::<16>().copied()?;
            Some(BarViewer { player, uuid })
        })
        .collect()
}

fn answered(ctx: &mut Ctx, cmd: &Command, answer: BarAnswer) {
    cmd.set_result(ctx, answer.result);
    cmd.succeed(ctx, answer.said);
}

/// The players among the targets; vanilla refuses any other entity here.
fn viewers(targets: &[Entity]) -> Result<Vec<BarViewer>, Error> {
    targets
        .iter()
        .map(|entity| {
            let player = entity.player.zip(uuid_bytes(&entity.uuid));
            let (player, uuid) = player.ok_or_else(|| {
                Error::new(
                    "Only players may be affected by this command, but the provided selector \
                     includes entities",
                )
            })?;
            Ok(BarViewer { player, uuid })
        })
        .collect()
}

impl BossBarCommand {
    fn change(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        id: &str,
        setting: BarSetting<'_>,
    ) -> Result<(), Error> {
        let online = online(ctx);
        let answer = self.bars.set(ctx, id, setting, &online)?;
        answered(ctx, cmd, answer);
        Ok(())
    }

    fn ask(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        id: &str,
        question: BarQuestion,
    ) -> Result<(), Error> {
        let online = online(ctx);
        let answer = self.bars.get(ctx, id, question, &online)?;
        answered(ctx, cmd, answer);
        Ok(())
    }
}

#[orewyn::handlers(id = "fallow:commands/bossbar")]
impl BossBarCommand {
    #[orewyn::react("orewyn:player/join")]
    fn joined(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerJoin>) {
        let Some(uuid) = uuid_bytes(&r.event.uuid) else {
            return;
        };
        let viewer = BarViewer {
            player: r.event.player,
            uuid,
        };
        if let Err(why) = self.bars.joined(ctx, viewer) {
            ctx.warn(why.message());
        }
    }

    /// Creates and changes boss bars
    #[orewyn::command("bossbar add <id:id> <name:component>", level = 2)]
    fn add(&mut self, ctx: &mut Ctx, cmd: &Command, id: &str, name: &str) -> Result<(), Error> {
        let answer = self.bars.add(ctx, id, name)?;
        answered(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command("bossbar remove <id:id>", level = 2)]
    fn remove(&mut self, ctx: &mut Ctx, cmd: &Command, id: &str) -> Result<(), Error> {
        let online = online(ctx);
        let answer = self.bars.remove(ctx, id, &online)?;
        answered(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command("bossbar list", level = 2)]
    fn list(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let answer = self.bars.list(ctx)?;
        cmd.set_result(ctx, answer.result);
        cmd.reply(ctx, answer.said);
        Ok(())
    }

    #[orewyn::command("bossbar set <id:id> name <name:component>", level = 2)]
    fn name(&mut self, ctx: &mut Ctx, cmd: &Command, id: &str, name: &str) -> Result<(), Error> {
        self.change(ctx, cmd, id, BarSetting::Name(name))
    }

    #[orewyn::command(
        "bossbar set <id:id> color <color:blue|green|pink|purple|red|white|yellow>",
        level = 2
    )]
    fn color(&mut self, ctx: &mut Ctx, cmd: &Command, id: &str, color: &str) -> Result<(), Error> {
        let color = match color {
            "blue" => BarColor::Blue,
            "green" => BarColor::Green,
            "pink" => BarColor::Pink,
            "purple" => BarColor::Purple,
            "red" => BarColor::Red,
            "yellow" => BarColor::Yellow,
            _ => BarColor::White,
        };
        self.change(ctx, cmd, id, BarSetting::Color(color))
    }

    #[orewyn::command(
        "bossbar set <id:id> style <style:progress|notched_6|notched_10|notched_12|notched_20>",
        level = 2
    )]
    fn style(&mut self, ctx: &mut Ctx, cmd: &Command, id: &str, style: &str) -> Result<(), Error> {
        let notches = style.strip_prefix("notched_").and_then(|n| n.parse().ok());
        self.change(ctx, cmd, id, BarSetting::Notches(notches.unwrap_or(0)))
    }

    #[orewyn::command("bossbar set <id:id> value <value:int(0..2147483647)>", level = 2)]
    fn value(&mut self, ctx: &mut Ctx, cmd: &Command, id: &str, value: i32) -> Result<(), Error> {
        self.change(ctx, cmd, id, BarSetting::Value(value))
    }

    #[orewyn::command("bossbar set <id:id> max <max:int(1..2147483647)>", level = 2)]
    fn max(&mut self, ctx: &mut Ctx, cmd: &Command, id: &str, max: i32) -> Result<(), Error> {
        self.change(ctx, cmd, id, BarSetting::Max(max))
    }

    #[orewyn::command("bossbar set <id:id> visible <visible:bool>", level = 2)]
    fn visible(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        id: &str,
        visible: bool,
    ) -> Result<(), Error> {
        self.change(ctx, cmd, id, BarSetting::Visible(visible))
    }

    #[orewyn::command("bossbar set <id:id> players [targets:entities]", level = 2)]
    fn players(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        id: &str,
        targets: Option<Vec<Entity>>,
    ) -> Result<(), Error> {
        let targets = viewers(&targets.unwrap_or_default())?;
        self.change(ctx, cmd, id, BarSetting::Players(&targets))
    }

    #[orewyn::command("bossbar get <id:id> value", level = 2)]
    fn get_value(&mut self, ctx: &mut Ctx, cmd: &Command, id: &str) -> Result<(), Error> {
        self.ask(ctx, cmd, id, BarQuestion::Value)
    }

    #[orewyn::command("bossbar get <id:id> max", level = 2)]
    fn get_max(&mut self, ctx: &mut Ctx, cmd: &Command, id: &str) -> Result<(), Error> {
        self.ask(ctx, cmd, id, BarQuestion::Max)
    }

    #[orewyn::command("bossbar get <id:id> visible", level = 2)]
    fn get_visible(&mut self, ctx: &mut Ctx, cmd: &Command, id: &str) -> Result<(), Error> {
        self.ask(ctx, cmd, id, BarQuestion::Visible)
    }

    #[orewyn::command("bossbar get <id:id> players", level = 2)]
    fn get_players(&mut self, ctx: &mut Ctx, cmd: &Command, id: &str) -> Result<(), Error> {
        self.ask(ctx, cmd, id, BarQuestion::Players)
    }
}
