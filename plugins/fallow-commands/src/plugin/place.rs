//! `/place`.

use fallow_commands::{Placing, place};
use fallow_world_gen::contract::Generators;
use fallow_world_gen::place::TemplateOrder;
use fallow_world_gen::structure::{Mirror, Rotation};
use orewyn::prelude::*;

use super::spawn::standing;

/// `/place`.
#[orewyn::plugin(id = "fallow:commands/place")]
#[derive(Default)]
pub(crate) struct PlaceCommand {
    generators: Generators,
}

#[orewyn::handlers(id = "fallow:commands/place")]
impl PlaceCommand {
    /// Places a feature
    #[orewyn::command("place feature <feature:word>", level = 2)]
    fn feature(&mut self, ctx: &mut Ctx, cmd: &Command, feature: &str) -> Result<(), Error> {
        self.run(ctx, cmd, None, Placing::Feature(feature))
    }

    #[orewyn::command("place feature <feature:word> <pos:block_pos>", level = 2)]
    fn feature_at(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        feature: &str,
        pos: BlockPos,
    ) -> Result<(), Error> {
        self.run(ctx, cmd, Some(pos), Placing::Feature(feature))
    }

    /// Generates jigsaw pieces
    #[orewyn::command(
        "place jigsaw <pool:word> <target:word> <max_depth:int(1..20)>",
        level = 2
    )]
    fn jigsaw(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        pool: &str,
        target: &str,
        max_depth: i32,
    ) -> Result<(), Error> {
        let what = Placing::Jigsaw {
            pool,
            target,
            depth: max_depth,
        };
        self.run(ctx, cmd, None, what)
    }

    #[orewyn::command(
        "place jigsaw <pool:word> <target:word> <max_depth:int(1..20)> <pos:block_pos>",
        level = 2
    )]
    #[allow(clippy::too_many_arguments, reason = "one for each argument")]
    fn jigsaw_at(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        pool: &str,
        target: &str,
        max_depth: i32,
        pos: BlockPos,
    ) -> Result<(), Error> {
        let what = Placing::Jigsaw {
            pool,
            target,
            depth: max_depth,
        };
        self.run(ctx, cmd, Some(pos), what)
    }

    /// Generates a structure
    #[orewyn::command("place structure <structure:structure>", level = 2)]
    fn structure(&mut self, ctx: &mut Ctx, cmd: &Command, structure: &str) -> Result<(), Error> {
        self.run(ctx, cmd, None, Placing::Structure(structure))
    }

    #[orewyn::command("place structure <structure:structure> <pos:block_pos>", level = 2)]
    fn structure_at(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        structure: &str,
        pos: BlockPos,
    ) -> Result<(), Error> {
        self.run(ctx, cmd, Some(pos), Placing::Structure(structure))
    }

    /// Loads a structure template
    #[orewyn::command("place template <template:word>", level = 2)]
    fn template(&mut self, ctx: &mut Ctx, cmd: &Command, template: &str) -> Result<(), Error> {
        self.run(ctx, cmd, None, order(template, "")?)
    }

    #[orewyn::command(
        "place template <template:word> <pos:block_pos> [options:text]",
        level = 2
    )]
    fn template_at(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        template: &str,
        pos: BlockPos,
        options: Option<&str>,
    ) -> Result<(), Error> {
        let what = order(template, options.unwrap_or_default())?;
        self.run(ctx, cmd, Some(pos), what)
    }

    /// Places `what` where the command says, or where its source stands.
    fn run(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        pos: Option<BlockPos>,
        what: Placing<'_>,
    ) -> Result<(), Error> {
        let at = pos.map_or_else(|| standing(cmd), <[i32; 3]>::from);
        let said = place(ctx, &mut self.generators, cmd.world(), at, what)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `[<rotation> [<mirror> [<integrity> [<seed> [strict]]]]]`.
fn order<'a>(template: &'a str, options: &str) -> Result<Placing<'a>, Error> {
    let mut words = options.split_whitespace();
    let bad = |word: &str| Error::new(format!("Incorrect argument for command: {word}"));
    let rotation = match words.next() {
        None | Some("none") => Rotation::None,
        Some("clockwise_90") => Rotation::Clockwise90,
        Some("180") => Rotation::Clockwise180,
        Some("counterclockwise_90") => Rotation::Counterclockwise90,
        Some(word) => return Err(bad(word)),
    };
    let mirror = match words.next() {
        None | Some("none") => Mirror::None,
        Some("left_right") => Mirror::LeftRight,
        Some("front_back") => Mirror::FrontBack,
        Some(word) => return Err(bad(word)),
    };
    let integrity = match words.next() {
        None => 1.0,
        Some(word) => word
            .parse()
            .ok()
            .filter(|i| (0.0..=1.0).contains(i))
            .ok_or_else(|| bad(word))?,
    };
    let seed = match words.next() {
        None => 0,
        Some(word) => i64::from(word.parse::<i32>().map_err(|_| bad(word))?),
    };
    let strict = match words.next() {
        None => false,
        Some("strict") => true,
        Some(word) => return Err(bad(word)),
    };
    if let Some(word) = words.next() {
        return Err(bad(word));
    }
    Ok(Placing::Template(TemplateOrder {
        template,
        at: [0; 3],
        rotation,
        mirror,
        integrity,
        seed,
        strict,
    }))
}
