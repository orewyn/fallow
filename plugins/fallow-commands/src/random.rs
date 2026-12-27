//! `/random`, with vanilla's numbers and messages, and the random sequences that keep
//! their place. [`Sequences`] needs `host:data/read`, `host:data/write` and
//! `host:worlds/read`.

use alloc::collections::BTreeMap;

use fallow_random::Xoroshiro128;
use orewyn::cmd::Range;
use orewyn::prelude::*;

/// The values that `value` and `roll` draw from, both ends included.
#[derive(Debug, Clone, Copy)]
pub struct RandomRange {
    min: i32,
    max: i32,
}

impl RandomRange {
    /// The range that was typed; an end that was left out is that of an `i32`.
    ///
    /// # Errors
    ///
    /// When it has fewer than 2 values or more than 2147483647, with vanilla's message.
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the instance takes whole numbers of an i32"
    )]
    pub fn new(range: Range) -> Result<Self, Error> {
        let min = range.min.map_or(i32::MIN, |v| v as i32);
        let max = range.max.map_or(i32::MAX, |v| v as i32);
        let span = i64::from(max) - i64::from(min);
        if span < 1 {
            let why = "The range of the random value must be at least 1";
            return Err(Error::from(String::from(why)));
        }
        if span >= i64::from(i32::MAX) {
            let why = "The range of the random value must be at most 2147483647";
            return Err(Error::from(String::from(why)));
        }
        Ok(Self { min, max })
    }

    /// The least and the greatest value.
    #[must_use]
    pub const fn ends(self) -> (i32, i32) {
        (self.min, self.max)
    }

    /// The next value of `source`.
    pub fn draw(self, source: &mut Xoroshiro128) -> i32 {
        let count = self.max.wrapping_sub(self.min).wrapping_add(1);
        source.int_below(count).wrapping_add(self.min)
    }
}

/// What a sequence is seeded with, as the arguments of `random reset` say it.
#[derive(Debug, Clone, Copy)]
pub struct Seeding {
    /// Added to the seed of the sequence.
    pub salt: i32,
    /// Whether the seed of the world takes part.
    pub world_seed: bool,
    /// Whether the name of the sequence takes part.
    pub sequence_id: bool,
}

impl Default for Seeding {
    fn default() -> Self {
        Self {
            salt: 0,
            world_seed: true,
            sequence_id: true,
        }
    }
}

impl Seeding {
    fn source(self, world_seed: i64, id: &str) -> Xoroshiro128 {
        let seed = if self.world_seed { world_seed } else { 0 };
        let name = self.sequence_id.then_some(id);
        Xoroshiro128::keyed(seed ^ i64::from(self.salt), name)
    }
}

/// Named random sequences. They are stored on a world, under a key of the plugin
/// that uses them, so they go on after a restart.
#[derive(Debug, Clone, Default)]
pub struct Sequences {
    seeding: Seeding,
    held: BTreeMap<String, Xoroshiro128>,
}

impl Sequences {
    /// The sequences of `world` under `key`, such as `acme:dice/sequences`.
    ///
    /// # Errors
    ///
    /// When there is no such world, or a permission is missing.
    pub fn load(ctx: &mut Ctx, world: &str, key: &str) -> Result<Self, Error> {
        let world = ctx.world(world)?;
        let stored = ctx.world_data(world)?.get(key);
        Ok(stored.as_ref().map(Self::read).unwrap_or_default())
    }

    /// Stores the sequences on `world` under `key`, from the end of the tick.
    ///
    /// # Errors
    ///
    /// When there is no such world, a permission is missing, or the sequences take
    /// more room than a world has for values.
    pub fn save(&self, ctx: &mut Ctx, world: &str, key: &str) -> Result<(), Error> {
        let world = ctx.world(world)?;
        ctx.set_world_data(world, key, self.write())
    }

    /// The next value of the sequence `id`, which starts from `world_seed` when it is
    /// new.
    pub fn draw(&mut self, world_seed: i64, id: &str, range: RandomRange) -> i32 {
        let seeding = self.seeding;
        let source = self.held.entry(id.to_string());
        range.draw(source.or_insert_with(|| seeding.source(world_seed, id)))
    }

    /// Starts the sequence `id` again, seeded by `seeding`, or else by what the last
    /// [`reset_all`](Self::reset_all) set.
    pub fn reset(&mut self, world_seed: i64, id: &str, seeding: Option<Seeding>) {
        let source = seeding.unwrap_or(self.seeding).source(world_seed, id);
        self.held.insert(id.to_string(), source);
    }

    /// Forgets every sequence, and says how many there were. A `seeding` also seeds
    /// every sequence from now on.
    pub fn reset_all(&mut self, seeding: Option<Seeding>) -> usize {
        self.seeding = seeding.unwrap_or(self.seeding);
        let count = self.held.len();
        self.held.clear();
        count
    }

    fn read(value: &DataValue) -> Self {
        let Some(group) = value.as_group() else {
            return Self::default();
        };
        let flag = |name| group.get(name).and_then(DataValue::as_bool);
        let salt = group.get("salt").and_then(DataValue::as_int);
        let seeding = Seeding {
            salt: salt.and_then(|s| i32::try_from(s).ok()).unwrap_or(0),
            world_seed: flag("world_seed").unwrap_or(true),
            sequence_id: flag("sequence_id").unwrap_or(true),
        };
        let held = group.get("sequences").and_then(DataValue::as_group);
        let held = held.into_iter().flatten().filter_map(|(id, state)| {
            let [lo, hi] = state.as_list()? else {
                return None;
            };
            let source = Xoroshiro128::from_halves(lo.as_int()?, hi.as_int()?);
            Some((id.clone(), source))
        });
        Self {
            seeding,
            held: held.collect(),
        }
    }

    fn write(&self) -> DataValue {
        let held = self.held.iter().map(|(id, source)| {
            let (lo, hi) = source.halves();
            let state = Vec::from([DataValue::Int(lo), DataValue::Int(hi)]);
            (id.clone(), DataValue::List(state))
        });
        let Seeding {
            salt,
            world_seed,
            sequence_id,
        } = self.seeding;
        DataValue::Group(BTreeMap::from([
            ("salt".to_string(), DataValue::Int(salt.into())),
            ("world_seed".to_string(), DataValue::Bool(world_seed)),
            ("sequence_id".to_string(), DataValue::Bool(sequence_id)),
            ("sequences".to_string(), DataValue::Group(held.collect())),
        ]))
    }
}
