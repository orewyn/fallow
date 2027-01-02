//! What a player does to a mob with the item in hand: takes milk and stew, the scute of an
//! armadillo, a sulfur cube or its block, the poppy of a copper golem, and a fish, an
//! axolotl or a tadpole itself, or gives a parrot a cookie.
//!
//! Each item is a click that the type answers, so Orewyn runs no rule of its own for it. A
//! click says what the item becomes; what needs the data of the mob waits for the answer.
//!
//! `ponytail:` a brown mooshroom eats no flower, so its stew is never suspicious. Upgrade
//! path: the food of a mooshroom.
//!
//! A dispenser takes from a mob by the [rules](crate::shearing) of its body instead: Orewyn
//! does what they say.
//!
//! `ponytail:` no `shear-entity` event, which only Orewyn raises, and no filled bucket for
//! advancements. Upgrade path: a custom event of the plugin, and the trigger.

use alloc::format;

use fallow_nearby::hear_but;
use orewyn::Uuid;
use orewyn::chunks::mobs::{ClickAnswer, MobAnswer, MobBatch, MobSense};
use orewyn::nbt_data::{DataTarget, Tag};
use orewyn::prelude::*;

use crate::tool::Tool;

mod caught;
mod taken;

/// The type that only clicks reach: it has no mind here.
pub(crate) const CUBE: &str = "sulfur_cube";
/// What a click waxes or scrapes a copper golem with.
pub(crate) const GOLEM_CLICKS: [&str; 8] = [
    "minecraft:honeycomb",
    "minecraft:wooden_axe",
    "minecraft:stone_axe",
    "minecraft:copper_axe",
    "minecraft:iron_axe",
    "minecraft:golden_axe",
    "minecraft:diamond_axe",
    "minecraft:netherite_axe",
];

const SHEARS: &str = "minecraft:shears";
const BUCKET: &str = "minecraft:bucket";
const BOWL: &str = "minecraft:bowl";
const WATER_BUCKET: &str = "minecraft:water_bucket";
/// What a water bucket takes, a baby too.
const SWIMMERS: [&str; 6] = [
    "axolotl",
    "cod",
    "pufferfish",
    "salmon",
    "tadpole",
    "tropical_fish",
];
const BRUSH: &str = "minecraft:brush";
/// What kills a parrot, the item of the `parrot_poisonous_food` tag.
const COOKIE: &str = "minecraft:cookie";
/// The most asks for data that wait.
const MOST: usize = 64;

/// The items that take something from a mob of the type, without `minecraft:`.
pub(crate) fn clicks(kind: &str) -> &'static [&'static str] {
    match kind {
        "cow" | "goat" => &[BUCKET],
        "mooshroom" => &[BUCKET, BOWL],
        "armadillo" => &[BRUSH],
        "parrot" => &[COOKIE],
        "copper_golem" => &[SHEARS],
        CUBE => &[SHEARS, BUCKET],
        kind if SWIMMERS.contains(&kind) => &[WATER_BUCKET],
        _ => &[],
    }
}

/// What waits for the data of a mob.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Deed {
    /// The voice of a milked goat.
    Bleat,
    Poppy,
    Block,
    Scoop,
    /// A swimmer of the type goes into the water bucket.
    Catch(&'static str),
}

/// A click whose mob is being read.
#[derive(Debug)]
struct Asked {
    ticket: Ticket,
    deed: Deed,
    mob: u128,
    feet: Vec3,
    world: WorldHandle,
    hand: Tool,
}

/// The takings of a plugin that runs the mobs.
#[derive(Debug, Default)]
pub struct Handwork {
    asked: Vec<Asked>,
}

/// A click of one of the items above, with who did it.
struct Click<'a> {
    mob: &'a MobSense,
    world: WorldHandle,
    hand: Tool,
}

/// The player who clicked, and the hand that holds the item.
fn clicker(ctx: &mut Ctx, id: u128, item: &str) -> Result<Option<Tool>, Error> {
    let Some(player) = ctx.player_by_uuid(Uuid(id))? else {
        return Ok(None);
    };
    for hand in [Hand::Main, Hand::Off] {
        let tool = Tool::of(ctx, player.handle, hand)?;
        if tool.held(ctx)?.is_some_and(|held| held.is(item)) {
            return Ok(Some(tool));
        }
    }
    Ok(None)
}

fn play(
    ctx: &mut Ctx,
    click: &Click<'_>,
    name: &str,
    category: SoundCategory,
) -> Result<(), Error> {
    let at = Vec3::new(click.mob.feet.x, click.mob.feet.y, click.mob.feet.z);
    let sound = Sound::new(name).category(category);
    hear_but(ctx, click.world, at, &sound, None)
}

impl Handwork {
    /// Answers the clicks of the mobs of `batch`, which are in `world`.
    pub fn clicked(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        batch: &MobBatch,
        answers: &mut [MobAnswer],
    ) {
        for mob in &batch.mobs {
            let Some(click) = &mob.clicked else {
                continue;
            };
            let item = click.item.as_str();
            if !clicks(&mob.kind).contains(&item) {
                continue;
            }
            let done = clicker(ctx, click.player, item).and_then(|hand| {
                let Some(hand) = hand else {
                    return Ok(None);
                };
                self.take(ctx, &Click { mob, world, hand }, item)
            });
            match done {
                Ok(Some(answer)) => {
                    if let Some(found) = answers.iter_mut().find(|a| a.number == mob.number) {
                        found.action.answer = Some(answer);
                    }
                }
                Ok(None) => {}
                Err(e) => ctx.warn(format!("could not take from a mob: {e}")),
            }
        }
    }

    /// Does what `item` does to the mob, and says what becomes of the item.
    fn take(
        &mut self,
        ctx: &mut Ctx,
        click: &Click<'_>,
        item: &str,
    ) -> Result<Option<ClickAnswer>, Error> {
        let mob = click.mob;
        // A baby gives nothing, but it does go into a bucket.
        let scooped = item == WATER_BUCKET || mob.kind == CUBE && item == BUCKET;
        if mob.baby && !scooped && item != COOKIE {
            return Ok(None);
        }
        match (mob.kind.as_str(), item) {
            (kind, WATER_BUCKET) => {
                if let Some(kind) = SWIMMERS.into_iter().find(|s| *s == kind) {
                    self.ask(ctx, click, Deed::Catch(kind))?;
                }
            }
            (CUBE, BUCKET) => self.ask(ctx, click, Deed::Scoop)?,
            (CUBE, SHEARS) => self.ask(ctx, click, Deed::Block)?,
            (_, SHEARS) => self.ask(ctx, click, Deed::Poppy)?,
            // Hurt past any health, by the player, as in vanilla.
            (_, COOKIE) => {
                let by = Uuid(mob.clicked.as_ref().map_or(0, |c| c.player));
                let parrot = Uuid(mob.id);
                ctx.damage_any_by(parrot, "minecraft:player_attack", 1024.0, by, None)?;
                return Ok(Some(ClickAnswer::Use));
            }
            (_, BRUSH) => taken::brush(ctx, click.world, mob.feet, click.hand)?,
            (_, BOWL) => {
                // The mooshroom's sound, which everyone hears from the server.
                play(ctx, click, "entity.mooshroom.milk", SoundCategory::Neutral)?;
                return Ok(Some(ClickAnswer::Become(
                    "minecraft:mushroom_stew".to_string(),
                )));
            }
            (kind, _) => {
                if kind == "goat" {
                    self.ask(ctx, click, Deed::Bleat)?;
                } else {
                    // The player's own sound, which their client played already.
                    let at = Vec3::new(mob.feet.x, mob.feet.y, mob.feet.z);
                    let sound = Sound::new("entity.cow.milk").category(SoundCategory::Player);
                    hear_but(ctx, click.world, at, &sound, Some(click.hand.player))?;
                }
                return Ok(Some(ClickAnswer::Become(
                    "minecraft:milk_bucket".to_string(),
                )));
            }
        }
        Ok(None)
    }

    fn ask(&mut self, ctx: &mut Ctx, click: &Click<'_>, deed: Deed) -> Result<(), Error> {
        let mob = click.mob.id;
        if self.asked.iter().any(|a| a.mob == mob && a.deed == deed) {
            return Ok(());
        }
        if self.asked.len() >= MOST {
            self.asked.remove(0);
        }
        self.asked.push(Asked {
            ticket: ctx.fetch_data(DataTarget::Entity(Uuid(mob)), "")?,
            deed,
            mob,
            feet: Vec3::new(click.mob.feet.x, click.mob.feet.y, click.mob.feet.z),
            world: click.world,
            hand: click.hand,
        });
        Ok(())
    }

    /// Takes in the data of a mob that was asked for.
    pub fn read(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<Tag>>) {
        let Some(at) = self.asked.iter().position(|a| a.ticket == reply.ticket) else {
            return;
        };
        let asked = self.asked.remove(at);
        // A mob that is gone by now has no data.
        let Some(Tag::Compound(data)) = reply.result.as_ref().ok().and_then(|d| d.first()) else {
            return;
        };
        if let Err(e) = taken::read(ctx, &asked, data) {
            ctx.warn(format!("could not take from a mob: {e}"));
        }
    }
}
