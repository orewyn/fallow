//! The world around one vault: what the rules ask, answered by host calls.

use fallow_trials::vault::{Cue, Room};
use orewyn::blocks::Level;
use orewyn::prelude::*;

/// The level events of vanilla: a vault wakes, sleeps and ejects.
const ACTIVATED: i32 = 3015;
const DEACTIVATED: i32 = 3016;
const EJECTED: i32 = 3017;

pub(super) struct At<'a, 'l> {
    ctx: &'a mut Ctx,
    level: &'a mut Level<'l>,
    pos: BlockPos,
    now: u64,
    ominous: i32,
    random: Random,
}

impl<'a, 'l> At<'a, 'l> {
    pub(super) fn new(
        ctx: &'a mut Ctx,
        level: &'a mut Level<'l>,
        at: BlockPos,
    ) -> Result<Self, Error> {
        let now = ctx.game_time(level.world())?;
        let state = level.get(at);
        let name = state.map(|s| ctx.block_state_name(s)).transpose()?;
        let ominous = name.is_some_and(|n| n.contains("ominous=true"));
        let random = level.random(at);
        Ok(Self {
            ctx,
            level,
            pos: at,
            now,
            ominous: ominous.into(),
            random,
        })
    }

    fn middle(&self) -> [f64; 3] {
        [self.pos.x, self.pos.y, self.pos.z].map(|c| f64::from(c) + 0.5)
    }

    /// One roll of the table for the vault, as `context` says.
    fn loot(&mut self, table: &str, mut context: LootContext<'_>) -> Vec<Item> {
        let [x, y, z] = self.middle();
        context.at = Some([x, y, z].into());
        let seed = self.random.below(1 << 62);
        context.seed = i64::try_from(seed).unwrap_or(1).max(1);
        match self.ctx.roll_loot_with(self.level.world(), table, &context) {
            Ok(items) => items,
            Err(e) => {
                self.ctx
                    .warn(alloc::format!("the loot table {table} gave nothing: {e}"));
                Vec::new()
            }
        }
    }

    /// What `player` gets for `key`.
    pub(super) fn roll(&mut self, table: &str, player: PlayerHandle, key: &Item) -> Vec<Item> {
        let luck = self.ctx.attribute_value(player, "minecraft:luck");
        #[expect(clippy::cast_possible_truncation, reason = "luck is small")]
        let luck = luck.unwrap_or(0.0) as f32;
        let context = LootContext {
            tool: Some(key),
            luck,
            ..LootContext::default()
        };
        self.loot(table, context)
    }

    fn sound(&mut self, name: &str, pitch: f32) {
        let sound = Sound::new(name).category(SoundCategory::Block).pitch(pitch);
        let world = self.level.world();
        if let Err(e) = self.ctx.play_sound_at(world, &sound, self.middle()) {
            self.ctx.warn(alloc::format!("no sound of a vault: {e}"));
        }
    }

    fn effect(&mut self, event: i32, data: i32) {
        if let Err(e) = self.level.effect(self.pos, event, data) {
            self.ctx.warn(alloc::format!("no effect of a vault: {e}"));
        }
    }

    /// A number around `middle`, as vanilla's `triangle` draws it.
    fn around(&mut self, middle: f64) -> f64 {
        /// The spread of a dispenser with accuracy 2.
        const SPREAD: f64 = 2.0 * 0.017_227_5;
        middle + SPREAD * (self.random.unit() - self.random.unit())
    }
}

impl Room for At<'_, '_> {
    fn now(&self) -> u64 {
        self.now
    }

    fn near(&mut self, range: f64) -> Vec<u128> {
        let players = match self.ctx.players() {
            Ok(players) => players,
            Err(e) => {
                self.ctx.warn(alloc::format!("a vault sees no player: {e}"));
                return Vec::new();
            }
        };
        let world = self.level.world();
        let within = |p: &OnlinePlayer| {
            let [x, y, z] = fallow_trials::block_of([p.position.x, p.position.y, p.position.z]);
            let square: f64 = [x - self.pos.x, y - self.pos.y, z - self.pos.z]
                .iter()
                .map(|&d| f64::from(d) * f64::from(d))
                .sum();
            p.world == world && square < range * range
        };
        players
            .iter()
            .filter(|p| within(p))
            .filter(|p| {
                !matches!(
                    self.ctx.game_mode(p.handle),
                    Ok(GameMode::Spectator) | Err(_)
                )
            })
            .map(|p| p.uuid.0)
            .collect()
    }

    fn show(&mut self, table: &str) -> Option<Item> {
        let mut items = self.loot(table, LootContext::default());
        let count = u64::try_from(items.len()).ok().filter(|&n| n > 0)?;
        let pick = usize::try_from(self.random.below(count)).ok()?;
        Some(items.swap_remove(pick))
    }

    fn eject(&mut self, item: &Item) {
        let [x, y, z] = self.middle();
        // 1.2 above the bottom of the block, less vanilla's drop of an upward throw.
        let from = [x, y - 0.5 + 1.2 - 0.125, z];
        let velocity = [self.around(0.0), self.around(0.2), self.around(0.0)];
        let world = self.level.world();
        if let Err(e) = self.ctx.spawn_item(world, from, velocity, item, 0) {
            self.ctx
                .warn(alloc::format!("a vault threw nothing out: {e}"));
        }
    }

    fn cue(&mut self, cue: Cue) {
        match cue {
            Cue::Activate => self.effect(ACTIVATED, self.ominous),
            Cue::Deactivate => self.effect(DEACTIVATED, self.ominous),
            Cue::Insert => self.sound("block.vault.insert_item", 1.0),
            Cue::WrongKey => self.sound("block.vault.insert_item_fail", 1.0),
            Cue::Paid => self.sound("block.vault.reject_rewarded_player", 1.0),
            Cue::Open => self.sound("block.vault.open_shutter", 1.0),
            Cue::Close => self.sound("block.vault.close_shutter", 1.0),
            Cue::Eject(pitch) => {
                self.effect(EJECTED, 0);
                self.sound("block.vault.eject_item", pitch);
            }
        }
    }
}
