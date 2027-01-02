//! What the vanilla mobs share, one module each. A mob is an [`Animal`]: the numbers and the
//! food that differ. Nothing here names a mob.

use alloc::vec::Vec;
use orewyn::chunks::{BlockPos, Vec3};

mod amphibian;
mod anger;
mod body;
mod breach;
mod breed;
mod collar;
mod cube;
mod curl;
mod day;
mod dig;
mod fish;
mod flee;
mod flit;
mod follow_owner;
mod follow_parent;
mod gift;
mod goal_set;
mod graze;
mod ground;
mod grudge;
mod guard;
mod head;
mod home;
mod hop;
mod hostile;
mod hover;
mod hunt;
mod lay;
mod leash;
mod look;
mod mind;
mod on_hit;
mod pack;
mod panic;
mod pollinate;
mod porter;
mod puff;
mod school;
mod sentry;
mod side;
mod sight;
mod sit;
mod squid;
mod steed;
mod stroll;
mod swell;
mod tempt;
#[cfg(test)]
mod tests;
mod town;
mod way;
mod wild;

pub use amphibian::{Amphibian, AmphibianMind, Notes};
pub use collar::DYES;
pub use cube::CubeMind;
pub use day::Activity;
pub use fish::FishMind;
pub use flit::FlitMind;
pub use gift::morning_gifts;
pub use guard::Guard;
pub use hostile::Hostile;
pub use mind::Mind;
pub use on_hit::{Gives, any_gives, bites_with_effects};
pub use pack::call_packs;
pub(crate) use porter::{PorterMind, reaches};
pub use school::Schools;
pub use sentry::{Sentry, SentryMind, Strikes};
pub use side::{Clash, Foe, take_sides};
pub use sight::Sights;
pub use squid::SquidMind;
pub(crate) use steed::mind as steed_mind;
pub use steed::{Steed, settle_mounts};
pub use town::{Bed, DoorMove, Townsfolk};
pub use wild::Wild;

use body::{Body, SEEN};
pub(crate) use body::{block_centre, distance_sq};

/// What differs between the animals.
#[derive(Debug, Clone, Copy)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts, not a state"
)]
pub struct Animal {
    /// The `max_health` attribute; `None` for one that cannot be hurt.
    pub health: Option<f32>,
    /// What a mob that turns on whoever hurts it does then.
    pub fights: Option<Fights>,
    /// The `flying_speed` attribute of a mob that flies. Such a mob hovers about, and
    /// has no goals of panic, strolling or looking, as `Bee` has none.
    pub flight: Option<f32>,
    /// A flier that comes down when nothing drives it, and that panics, sits and follows its
    /// owner on the wing, as `Parrot`. One that does not hovers where it is, as `Bee`.
    pub perches: bool,
    /// It gathers nectar from the items of `food` and lives in a hive.
    pub hive: bool,
    /// The speed modifier of running away when hurt.
    pub panic: f32,
    /// The `movement_speed` attribute.
    pub speed: f32,
    /// The speed modifier of a stroll.
    pub stroll: f32,
    /// The speed modifier of following food.
    pub tempt: f32,
    /// The items and `#` item tags that it follows.
    pub food: &'static [&'static str],
    /// The speed modifier of a baby that follows a grown one.
    pub follow_parent: f32,
    /// The items and `#` item tags that it breeds and grows by.
    pub feeds: &'static [&'static str],
    /// What tames it.
    pub tamed_by: Option<Tames>,
    /// Whether it keeps away from players until it is tamed.
    pub shy: bool,
    /// Whether it eats grass.
    pub grazes: bool,
    /// Whether a grown one lays an egg, or sheds what its kind sheds, from time to time.
    pub lays: bool,
    /// Whether it sniffs out places, digs there and drops what its laying rule says.
    pub digs: bool,
    /// The item that two of them drop in place of a baby.
    pub egg: Option<&'static str>,
    /// Whether it rolls up when it is scared, and panics only at its surroundings.
    pub curls: bool,
    /// What a rabbit does that the others do not.
    pub hare: Option<Hare>,
    /// What one that guards its young does. It only panics at whoever hurts it while it is a
    /// baby, and a grown one does not call others unless a baby is hurt.
    pub guards: Option<Guard>,
    /// What one that hunts and forages for itself does.
    pub wild: Option<&'static Wild>,
    /// What one that goes for players on sight does.
    pub hostile: Option<&'static Hostile>,
}

/// A rabbit hops, runs from players and follows no grown one.
#[derive(Debug, Clone, Copy)]
pub struct Hare {
    /// The speed modifier of running from a player.
    pub flee: f32,
    /// The speed modifier of walking to a mate.
    pub breed: f32,
    /// The blocks within which a player draws its eyes.
    pub look: f64,
}

/// What tames a mob, and what a tamed one does.
#[derive(Debug, Clone, Copy)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts, not a state"
)]
pub struct Tames {
    /// The items and `#` item tags, any of which tames it.
    pub items: &'static [&'static str],
    /// It only comes to trust players: it has no owner and does not sit.
    pub trusts: bool,
    /// It brings its owner a gift when they wake in the morning.
    pub gifts: bool,
    /// Only tamed ones breed.
    pub breeds_tamed: bool,
    /// Its owner dyes its collar.
    pub collar: bool,
    /// One use of an item in this many tames it.
    pub one_in: u32,
    /// The blocks from its owner at which a tamed one sets off, and at which it stops.
    pub follows: [f64; 2],
}

impl Tames {
    /// One that `items` give an owner.
    #[must_use]
    pub const fn owned(items: &'static [&'static str]) -> Self {
        Self {
            items,
            trusts: false,
            gifts: false,
            breeds_tamed: false,
            collar: false,
            one_in: 3,
            follows: [10.0, 2.0],
        }
    }
}

/// The numbers of a mob that turns on whoever hurts it.
#[derive(Debug, Clone, Copy)]
pub struct Fights {
    /// The `attack_damage` attribute.
    pub damage: f32,
    /// The speed modifier of running after its target.
    pub chase: f32,
    /// The `max_health` of a tamed one.
    pub tamed_health: f32,
}

/// Where a goal wants the mob to walk.
#[derive(Debug, Clone, PartialEq)]
enum Wanted {
    /// The first of these blocks that it can stand on, near its own.
    Stroll(Vec<BlockPos>, f32),
    /// The feet of someone.
    Follow(Vec3, f32),
    /// Nowhere: stop.
    Stay,
    /// Through the air to the place that these stand for: each a block and the most
    /// blocks above its ground.
    Hover(Vec<(BlockPos, i32)>),
    /// At once to the first of these blocks that it can stand on.
    Teleport(Vec<BlockPos>),
}

/// The block in which `position` is, as the coordinates that [`MobWorld`] takes.
///
/// [`MobWorld`]: orewyn::chunks::mobs::MobWorld
fn block_of(position: impl Into<Vec3>) -> BlockPos {
    orewyn::mobs::block_of(position)
}
