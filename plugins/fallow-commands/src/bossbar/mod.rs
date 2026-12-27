//! `/bossbar`, with vanilla's messages. A [`BossBarStore`] keeps the bars on a world, so they
//! are there after a restart, and shows them to their players.

mod ops;
mod said;
mod saved;
mod set;

use alloc::format;

use orewyn::prelude::*;

pub use set::BarSetting;

/// The key of the bars of `fallow:commands/bossbar`.
const KEY: &str = "fallow:commands/bossbar/bars";
/// The world that keeps the bars when the setting `world` names none.
const WORLD: &str = "orewyn:world";

/// What a command answers, and the number that `execute store` reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarAnswer {
    /// Vanilla's message.
    pub said: Text,
    /// Vanilla's result.
    pub result: i32,
}

/// A player who is online.
#[derive(Debug, Clone, Copy)]
pub struct BarViewer {
    /// The handle of this session.
    pub player: PlayerHandle,
    /// The UUID, which a bar keeps over sessions.
    pub uuid: [u8; 16],
}

/// What `/bossbar get` reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarQuestion {
    /// `value`.
    Value,
    /// `max`.
    Max,
    /// `visible`.
    Visible,
    /// `players`.
    Players,
}

/// One boss bar.
#[derive(Debug, Clone, PartialEq)]
struct Bar {
    id: String,
    /// The number that the client knows it by.
    number: u32,
    /// The text component as the command got it.
    name: String,
    color: BarColor,
    notches: u8,
    value: i32,
    max: i32,
    visible: bool,
    players: Vec<[u8; 16]>,
}

impl Bar {
    fn shows_to(&self, uuid: [u8; 16]) -> bool {
        self.visible && self.players.contains(&uuid)
    }

    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        reason = "a share of the bar"
    )]
    fn progress(&self) -> f32 {
        (f64::from(self.value) / f64::from(self.max)) as f32
    }

    fn show(&self, ctx: &mut Ctx, player: PlayerHandle) -> Result<(), Error> {
        let name = ctx.parse_text(&self.name)?;
        let progress = self.progress().clamp(0.0, 1.0);
        ctx.boss_bar(
            player,
            self.number,
            &name,
            progress,
            self.color,
            self.notches,
        )
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Bars {
    /// The number of the next bar.
    next: u32,
    bars: Vec<Bar>,
}

impl Bars {
    fn index(&self, id: &str) -> Result<usize, Error> {
        let id = full_id(id);
        let found = self.bars.iter().position(|bar| bar.id == id);
        found.ok_or_else(|| Error::from(format!("No bossbar exists with the ID '{id}'")))
    }
}

fn full_id(id: &str) -> String {
    if id.contains(':') {
        String::from(id)
    } else {
        format!("minecraft:{id}")
    }
}

/// The bytes of a UUID written as text.
#[must_use]
pub fn uuid_bytes(uuid: &str) -> Option<[u8; 16]> {
    let mut digits = uuid.chars().filter(|c| *c != '-').map(|c| c.to_digit(16));
    let mut out = [0; 16];
    for byte in &mut out {
        let (high, low) = (digits.next()??, digits.next()??);
        *byte = u8::try_from(high * 16 + low).ok()?;
    }
    digits.next().is_none().then_some(out)
}

/// The boss bars of one plugin. It reads them from their world when first asked, and holds
/// them: a write reaches the world at the end of the tick, so two commands of one tick could
/// not both read it.
///
/// The world is the setting `world`, else `orewyn:world`. The plugin needs
/// `host:data/read`, `host:data/write`, `host:display/write`, `host:players/state`,
/// `host:settings/read` and `host:worlds/read`.
#[derive(Debug)]
pub struct BossBarStore {
    key: &'static str,
    loaded: Option<Bars>,
}

impl Default for BossBarStore {
    /// The store of the command.
    fn default() -> Self {
        Self::new(KEY)
    }
}

impl BossBarStore {
    /// A store under `key`, which starts with the ID of the plugin that holds it.
    #[must_use]
    pub const fn new(key: &'static str) -> Self {
        Self { key, loaded: None }
    }

    fn world(ctx: &mut Ctx) -> Result<WorldHandle, Error> {
        let name = ctx.setting("world");
        let name = name.as_deref().unwrap_or(WORLD);
        ctx.world(name).map_err(|_| {
            Error::from(format!(
                "Boss bars are kept on the world {name}, which is not there; set `world` in \
                 the config.toml of the plugin"
            ))
        })
    }

    fn bars(&mut self, ctx: &mut Ctx) -> Result<&Bars, Error> {
        let bars = if let Some(bars) = self.loaded.take() {
            bars
        } else {
            let world = Self::world(ctx)?;
            let kept = ctx.world_data(world)?.get(self.key);
            kept.as_ref().map(saved::read).unwrap_or_default()
        };
        Ok(self.loaded.insert(bars))
    }

    /// Saves `bars`; they count only when the world takes them.
    fn keep(&mut self, ctx: &mut Ctx, bars: Bars) -> Result<(), Error> {
        let world = Self::world(ctx)?;
        ctx.set_world_data(world, self.key, saved::write(&bars))?;
        self.loaded = Some(bars);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::uuid_bytes;

    #[test]
    fn a_uuid_is_sixteen_bytes() {
        let bytes = uuid_bytes("00112233-4455-6677-8899-aabbccddeeff");
        assert_eq!(bytes.map(|b| (b[0], b[1], b[15])), Some((0, 0x11, 0xff)));
        assert_eq!(uuid_bytes("0011"), None);
    }
}
