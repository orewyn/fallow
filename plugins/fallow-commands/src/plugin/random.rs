//! `/random`.

use fallow_commands::{RandomRange, Seeding, Sequences, Xoroshiro128, tell_everyone};
use orewyn::cmd::Range;
use orewyn::prelude::*;

/// Where the plugin keeps its sequences.
const KEY: &str = "fallow:commands/random/sequences";
/// The world that keeps them when the setting `world` names none.
const WORLD: &str = "orewyn:world";

/// `/random`.
#[orewyn::plugin(id = "fallow:commands/random")]
#[derive(Default)]
pub(crate) struct RandomCommand {
    /// The sequences as this tick left them: a stored value shows from the next tick.
    held: Option<(u64, Sequences)>,
    /// Draws the numbers that name no sequence.
    unnamed: Option<Xoroshiro128>,
}

impl RandomCommand {
    /// Changes the sequences, with the seed of the world that keeps them, and stores
    /// them.
    fn change<T>(
        &mut self,
        ctx: &mut Ctx,
        change: impl FnOnce(&mut Sequences, i64) -> T,
    ) -> Result<T, Error> {
        let tick = ctx.tick();
        let named = ctx.setting("world");
        let world = named.as_deref().unwrap_or(WORLD);
        let handle = ctx.world(world).map_err(|_| {
            Error::from(format!(
                "Random sequences are kept on the world {world}, which is not there; set \
                 `world` in the config.toml of the plugin"
            ))
        })?;
        let seed = ctx.seed(handle)?;
        // A copy, so that a save that fails leaves what this tick drew before.
        let mut sequences = match &self.held {
            Some((at, held)) if *at == tick => held.clone(),
            _ => Sequences::load(ctx, world, KEY)?,
        };
        let out = change(&mut sequences, seed);
        sequences.save(ctx, world, KEY)?;
        self.held = Some((tick, sequences));
        Ok(out)
    }

    /// The number that `value` and `roll` show, from a sequence when one is named.
    fn draw(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        range: RandomRange,
        id: Option<&str>,
    ) -> Result<i32, Error> {
        if let Some(id) = id {
            return self.change(ctx, |sequences, seed| sequences.draw(seed, id, range));
        }
        let source = if let Some(source) = &mut self.unnamed {
            source
        } else {
            // A plugin has no random source of the system. The game time goes on over
            // a restart, so the numbers do not start again.
            let world = ctx.world(cmd.world())?;
            let seed = ctx.seed(world)? ^ ctx.game_time(world)?.cast_signed();
            self.unnamed.insert(Xoroshiro128::new(seed))
        };
        Ok(range.draw(source))
    }

    fn value_of(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        range: Range,
        id: Option<&str>,
    ) -> Result<(), Error> {
        let value = self.draw(ctx, cmd, RandomRange::new(range)?, id)?;
        cmd.set_result(ctx, value);
        cmd.reply(ctx, text!("Randomized value: {value}"));
        Ok(())
    }

    fn roll_of(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        range: Range,
        id: Option<&str>,
    ) -> Result<(), Error> {
        let range = RandomRange::new(range)?;
        let value = self.draw(ctx, cmd, range, id)?;
        let (min, max) = range.ends();
        let name = match cmd.player() {
            Ok(player) => ctx.player_name(player)?,
            Err(_) => String::from("Server"),
        };
        let line = format!("{name} rolled {value} (from {min} to {max})");
        cmd.set_result(ctx, value);
        // The console and RCON are not among the players.
        if cmd.sender.is_none() {
            cmd.reply(ctx, text!("{line}"));
        }
        tell_everyone(ctx, &line)
    }

    fn reset_one(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        id: &str,
        seeding: Option<Seeding>,
    ) -> Result<(), Error> {
        self.change(ctx, |sequences, seed| {
            sequences.reset(seed, id, seeding);
        })?;
        cmd.reply(ctx, text!("Reset random sequence {id}"));
        Ok(())
    }

    fn reset_every(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        seeding: Option<Seeding>,
    ) -> Result<(), Error> {
        let count = self.change(ctx, |sequences, _| sequences.reset_all(seeding))?;
        cmd.set_result(ctx, i32::try_from(count).unwrap_or(i32::MAX));
        cmd.reply(ctx, text!("Reset {count} random sequence(s)"));
        Ok(())
    }
}

/// The seeding that `<seed> [includeWorldSeed] [includeSequenceId]` stands for, or `None`
/// without them.
fn seeding(words: &[&str]) -> Result<Option<Seeding>, Error> {
    let flag = |at: usize| match words.get(at) {
        None | Some(&"true") => Ok(true),
        Some(&"false") => Ok(false),
        Some(word) => Err(Error::from(format!(
            "Invalid boolean, expected 'true' or 'false' but found '{word}'"
        ))),
    };
    let Some(seed) = words.first() else {
        return Ok(None);
    };
    if words.len() > 3 {
        return Err(Error::from(String::from("Incorrect argument for command")));
    }
    let salt = seed
        .parse()
        .map_err(|_| Error::from(format!("Invalid integer '{seed}'")))?;
    Ok(Some(Seeding {
        salt,
        world_seed: flag(1)?,
        sequence_id: flag(2)?,
    }))
}

/// The ID that a word stands for, in the namespace `minecraft` when it names none.
fn sequence_id(word: &str) -> Result<String, Error> {
    let (space, path) = word.split_once(':').unwrap_or(("minecraft", word));
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "_.-".contains(c);
    let space = if space.is_empty() { "minecraft" } else { space };
    if !space.chars().all(allowed) || !path.chars().all(|c| allowed(c) || c == '/') {
        return Err(Error::from(format!("Invalid ID '{word}'")));
    }
    Ok(format!("{space}:{path}"))
}

#[orewyn::handlers(id = "fallow:commands/random")]
impl RandomCommand {
    /// Draws random numbers
    #[orewyn::command("random value <range:int_range>")]
    fn value(&mut self, ctx: &mut Ctx, cmd: &Command, range: Range) -> Result<(), Error> {
        self.value_of(ctx, cmd, range, None)
    }

    #[orewyn::command("random value <range:int_range> <sequence:id>", level = 2)]
    fn value_in(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        range: Range,
        sequence: &str,
    ) -> Result<(), Error> {
        self.value_of(ctx, cmd, range, Some(sequence))
    }

    #[orewyn::command("random roll <range:int_range>")]
    fn roll(&mut self, ctx: &mut Ctx, cmd: &Command, range: Range) -> Result<(), Error> {
        self.roll_of(ctx, cmd, range, None)
    }

    #[orewyn::command("random roll <range:int_range> <sequence:id>", level = 2)]
    fn roll_in(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        range: Range,
        sequence: &str,
    ) -> Result<(), Error> {
        self.roll_of(ctx, cmd, range, Some(sequence))
    }

    // One argument of free text: a pattern cannot hold the word `*`.
    #[orewyn::command("random reset <arguments:text>", level = 2)]
    fn reset(&mut self, ctx: &mut Ctx, cmd: &Command, arguments: &str) -> Result<(), Error> {
        let mut words = arguments.split_whitespace();
        let target = words.next().unwrap_or_default();
        let seeding = seeding(&words.collect::<Vec<_>>())?;
        if target == "*" {
            return self.reset_every(ctx, cmd, seeding);
        }
        self.reset_one(ctx, cmd, &sequence_id(target)?, seeding)
    }
}
