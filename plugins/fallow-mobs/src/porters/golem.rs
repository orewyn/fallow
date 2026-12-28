//! One golem from tick to tick: its errand, its age and what clients see of it.

use alloc::format;

use fallow_nearby::hear;
use orewyn::chunks::mobs::{ClickAnswer, MobLooks, MobSense};
use orewyn::entities::StandSlot;
use orewyn::nbt_data::{Compound, DataTarget, Tag};
use orewyn::prelude::*;

use super::Order;
use super::load;
use super::statue;
use super::trip::{self, Trip};
use super::weather::{Clicked, STAGES, Weather};

/// The ticks before its first errand, at least, and the spread.
const WAKE: [u64; 2] = [60, 40];
/// Keeps the draws of golems apart from other draws.
const SALT: u64 = 0x676f_6c65;

pub(super) fn uuid(id: u128) -> String {
    format!("{id:032x}")
}

pub(super) struct Golem {
    pub(super) trip: Trip,
    /// The chests that this errand has tried.
    pub(super) seen: Vec<[i32; 3]>,
    /// The item that it carries, once its data is read for a chest.
    pub(super) hand: Option<Item>,
    pub(super) asked_hand: Option<Ticket>,
    /// Its age, once its data is read.
    pub(super) weather: Option<Weather>,
    asked: Option<Ticket>,
    /// Its name, which a statue keeps.
    pub(super) name: Option<Tag>,
    /// The stage and state that clients were told last.
    shown: Option<(u8, &'static str)>,
}

impl core::fmt::Debug for Golem {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Golem")
            .field("trip", &self.trip)
            .field("weather", &self.weather)
            .finish_non_exhaustive()
    }
}

/// The age that the saved data of a golem gives.
fn age(data: &Compound) -> Weather {
    let stage = match data.get("weather_state") {
        Some(Tag::String(name)) => STAGES.iter().position(|s| s == name),
        _ => None,
    };
    let next = match data.get("next_weather_age") {
        Some(Tag::Long(at)) => *at,
        _ => Weather::NEW.next,
    };
    Weather {
        stage: stage.and_then(|s| u8::try_from(s).ok()).unwrap_or(0),
        next,
    }
}

fn stage_name(stage: u8) -> &'static str {
    STAGES.get(usize::from(stage)).copied().unwrap_or(STAGES[0])
}

impl Golem {
    pub(super) fn new(ctx: &mut Ctx, id: u128, now: u64) -> Result<Self, Error> {
        let spread = ctx.random(id_seed(id)).unit();
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss,
            reason = "below the spread"
        )]
        let wait = WAKE[0] + (spread * WAKE[1] as f64) as u64;
        Ok(Self {
            trip: Trip::Rest { until: now + wait },
            seen: Vec::new(),
            hand: None,
            asked_hand: None,
            weather: None,
            asked: Some(ctx.fetch_data(DataTarget::Entity(&uuid(id)), "")?),
            name: None,
            shown: None,
        })
    }

    pub(super) fn read(&mut self, ticket: Ticket, data: Option<&Tag>) -> bool {
        if self.asked_hand == Some(ticket) {
            self.asked_hand = None;
            self.hand = data.and_then(load::item);
            return true;
        }
        if self.asked != Some(ticket) {
            return false;
        }
        self.asked = None;
        if let Some(Tag::Compound(data)) = data {
            self.weather = Some(age(data));
            self.name = data.get("CustomName").cloned();
        }
        true
    }

    pub(super) fn hear(
        ctx: &mut Ctx,
        world: WorldHandle,
        feet: [f64; 3],
        name: &str,
    ) -> Result<(), Error> {
        let sound = Sound::new(name).category(SoundCategory::Neutral);
        hear(ctx, world, Vec3::new(feet[0], feet[1], feet[2]), &sound)
    }

    pub(super) fn hold(ctx: &mut Ctx, id: u128, item: Option<Item>) -> Result<(), Error> {
        ctx.equip_any(&uuid(id), &[(StandSlot::MainHand, item)])
    }

    /// Writes its age where vanilla saves it.
    fn keep_age(ctx: &mut Ctx, id: u128, weather: Weather) -> Result<(), Error> {
        let data = Compound::from([
            (
                "weather_state".into(),
                Tag::String(stage_name(weather.stage).into()),
            ),
            ("next_weather_age".into(), Tag::Long(weather.next)),
        ]);
        ctx.merge_data_tag(DataTarget::Entity(&uuid(id)), "", Tag::Compound(data))
    }

    /// Ages it and answers a click.
    fn weather(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        now: u64,
        mob: &MobSense,
    ) -> Result<Option<ClickAnswer>, Error> {
        let Some(mut weather) = self.weather else {
            return Ok(None);
        };
        let mut random = ctx.random(id_seed(mob.id) ^ SALT);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss,
            reason = "below the span"
        )]
        let mut changed = weather.tick(now, |span| (random.unit() * span as f64) as u64);
        let clicked = mob.clicked.as_ref().and_then(|c| weather.click(&c.item));
        if let Some(clicked) = clicked {
            changed = true;
            let sound = match clicked {
                Clicked::Waxed => "item.honeycomb.wax_on",
                Clicked::Unwaxed | Clicked::Scraped => "item.axe.scrape",
            };
            Self::hear(ctx, world, mob.feet, sound)?;
        }
        if changed {
            Self::keep_age(ctx, mob.id, weather)?;
        }
        self.weather = Some(weather);
        // `ponytail:` an axe takes no damage, for a click can only use an item up or change
        // it. Upgrade path: an answer that damages.
        Ok((clicked == Some(Clicked::Waxed)).then_some(ClickAnswer::Use))
    }

    /// What it does in this tick, and where it walks, which goes into `mob` as its target.
    pub(super) fn tick(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        now: u64,
        mob: &mut MobSense,
    ) -> Result<Order, Error> {
        let answer = self.weather(ctx, world, now, mob)?;
        let throws = statue::turn(self, ctx, world, mob)?;
        mob.target = trip::step(self, ctx, world, now, mob)?;
        let state = match self.trip {
            Trip::Open { act, .. } => act.state(),
            _ => "idle",
        };
        let age = self.weather.map_or(0, |w| w.stage);
        let mut looks = MobLooks::default();
        if self.weather.is_some() && self.shown != Some((age, state)) {
            self.shown = Some((age, state));
            looks = looks
                .name("weather_state", stage_name(age))
                .name("state", state);
        }
        Ok(Order {
            number: mob.number,
            looks,
            answer,
            throws,
            keeps: mob.held.is_some(),
        })
    }
}

/// The draws of one golem.
#[expect(clippy::cast_possible_truncation, reason = "a seed")]
pub(super) const fn id_seed(id: u128) -> u64 {
    id as u64
}
