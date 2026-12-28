//! What a mob does for its own sake: it sits down to eat what it picked up, and its
//! personality, which its plugin tells as the variant of its senses, has it roll, sneeze
//! or lie on its back.

use orewyn::chunks::mobs::{MobAction, MobAttributes, MobLooks, MobSenses, MobWorld};
use orewyn::chunks::physics::Drive;
use orewyn::chunks::ticks::TickRandom;
use orewyn::mobs::block_of;

use super::Mind;
use super::wild::fetch::ahead;

/// The least ticks of a meal, and then the chance in this many of ending it each tick.
const MEAL: u32 = 80;
const MEAL_ENDS: u32 = 20;
const ROLL: u32 = 32;
const SNEEZE: u32 = 20;
/// The ticks of a roll at which it hops, and how hard.
const HOPS: [u32; 4] = [1, 7, 15, 23];
const HOP: f32 = 0.27;
/// The chances of one in this many each tick.
const PLAYFUL_ROLLS: u32 = 60;
const BABY_ROLLS: u32 = 500;
const WEAK_SNEEZES: u32 = 500;
const SNEEZES: u32 = 6_000;
const LOLLS: u32 = 400;
const RISES: u32 = 2_000;
/// The health of a weak one and the speed of a lazy one.
const WEAK_HEALTH: f32 = 10.0;
const LAZY_SPEED: f32 = 0.07;
const JUMP: f64 = 0.42;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Antic {
    Eats,
    Rolls,
    Sneezes,
    Lolls,
}

impl Antic {
    /// The keys of the looks that show it.
    fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Eats => &["sitting", "eating"],
            Self::Rolls => &["rolling"],
            Self::Sneezes => &["sneezing"],
            Self::Lolls => &["on_back"],
        }
    }

    fn looks(self, on: bool) -> MobLooks {
        let keys = self.keys().iter();
        keys.fold(MobLooks::default(), |looks, key| looks.flag(key, on))
    }
}

/// What one that idles does, from tick to tick.
#[derive(Debug)]
pub(super) struct Antics {
    /// The items that it sits down to eat.
    eats: &'static [&'static str],
    now: Option<Antic>,
    ticks: u32,
}

/// What a tick of one that idles leaves to do.
struct Turn {
    looks: MobLooks,
    /// Whether it drops what it holds, as it stopped eating before the end.
    drops: bool,
}

impl Antics {
    pub(super) fn new(eats: &'static [&'static str]) -> Self {
        Self {
            eats,
            now: None,
            ticks: 0,
        }
    }

    /// What it starts now, if anything.
    fn start(&self, senses: &MobSenses<'_>, random: &mut TickRandom) -> Option<Antic> {
        let holds = senses
            .held
            .is_some_and(|h| self.eats.contains(&h.item.as_str()));
        if holds {
            return Some(Antic::Eats);
        }
        let mut chance = |one_in| random.next_below(one_in) == 0;
        let is = |personality| senses.variant == Some(personality);
        let playful = is("playful");
        if senses.baby && chance(if is("weak") { WEAK_SNEEZES } else { SNEEZES }) {
            Some(Antic::Sneezes)
        } else if (senses.baby || playful)
            && chance(if playful { PLAYFUL_ROLLS } else { BABY_ROLLS })
        {
            Some(Antic::Rolls)
        } else {
            (is("lazy") && chance(LOLLS)).then_some(Antic::Lolls)
        }
    }

    /// Whether `antic` is over, `ticks` after it started.
    fn done(antic: Antic, ticks: u32, random: &mut TickRandom) -> bool {
        match antic {
            Antic::Eats => ticks > MEAL && random.next_below(MEAL_ENDS) == 0,
            Antic::Rolls => ticks >= ROLL,
            Antic::Sneezes => ticks >= SNEEZE,
            Antic::Lolls => random.next_below(RISES) == 0,
        }
    }

    /// One tick. `calm` is false for one that has something else to do. `None` for one that
    /// does nothing of its own.
    fn tick(
        &mut self,
        senses: &MobSenses<'_>,
        calm: bool,
        random: &mut TickRandom,
    ) -> Option<Turn> {
        let Some(antic) = self.now else {
            let antic = self.start(senses, random).filter(|_| calm)?;
            (self.now, self.ticks) = (Some(antic), 0);
            return Some(Turn {
                looks: antic.looks(true),
                drops: false,
            });
        };
        self.ticks += 1;
        let gone = antic == Antic::Eats && senses.held.is_none();
        if calm && !gone && !Self::done(antic, self.ticks, random) {
            return Some(Turn {
                looks: MobLooks::default(),
                drops: false,
            });
        }
        self.now = None;
        Some(Turn {
            looks: antic.looks(false),
            drops: antic == Antic::Eats && !calm && !gone,
        })
    }
}

impl Mind {
    /// The tick of one that does something of its own; `None` for one that does not.
    pub(super) fn antic(
        &mut self,
        senses: &MobSenses<'_>,
        world: &dyn MobWorld,
    ) -> Option<MobAction> {
        let calm = senses.on_ground
            && !senses.hurt
            && !senses.in_love
            && senses.leash.is_none()
            && !world.water(block_of(senses.feet));
        let antics = self.antics.as_mut()?;
        // A hop of a roll leaves the ground.
        let rolling = antics.now == Some(Antic::Rolls);
        let turn = antics.tick(senses, calm || rolling, &mut self.body.random)?;
        let (rolls, ticks) = (antics.now == Some(Antic::Rolls), antics.ticks);
        (self.path, self.body.wanted) = (None, None);
        let ahead_of = turn.drops.then(|| ahead(senses.feet, senses.yaw));
        Some(MobAction {
            drive: Drive {
                ahead: if rolls { 1.0 } else { 0.0 },
                speed: if rolls { self.speed } else { 0.0 },
                floats: true,
                ..Drive::default()
            },
            hop: (rolls && HOPS.contains(&ticks)).then_some(HOP),
            looks: turn.looks,
            throw_item: ahead_of,
            attributes: self.grow(senses),
            ..MobAction::facing(senses.yaw)
        })
    }

    /// The health and speed that the personality of one that idles gives it, once.
    pub(super) fn grow(&mut self, senses: &MobSenses<'_>) -> Option<MobAttributes> {
        self.antics.as_ref()?;
        let personality = senses.variant?;
        if personality == "lazy" {
            self.speed = LAZY_SPEED;
        }
        if senses.attributes.is_some() {
            return None;
        }
        let health = if personality == "weak" {
            WEAK_HEALTH
        } else {
            self.health
        };
        Some(MobAttributes {
            speed: f64::from(self.speed),
            jump: JUMP,
            health,
            strength: 0,
        })
    }
}
