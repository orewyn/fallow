//! `/attribute`, with vanilla's messages.

mod kinds;
mod saved;
mod target;

use alloc::format;

use orewyn::cmd::Entity;
use orewyn::players::{AttributeModifier, ModifierOperation};
use orewyn::prelude::*;

use crate::teleport::called;
use kinds::Kind;
pub use saved::AttributeStore;

/// The most modifiers that the instance keeps on one attribute.
const MOST_MODIFIERS: usize = 64;

/// What `/attribute` asks or changes. A `scale` multiplies the result, not the message.
#[derive(Debug, Clone, Copy)]
pub enum AttributeRequest<'a> {
    /// `get`: the value with its modifiers.
    Value {
        /// The scale of the result.
        scale: f64,
    },
    /// `base get`.
    Base {
        /// The scale of the result.
        scale: f64,
    },
    /// `base set`.
    SetBase(f64),
    /// `base reset`.
    ResetBase,
    /// `modifier add`.
    Add {
        /// The `namespace:path` of the modifier.
        id: &'a str,
        /// Its amount.
        amount: f64,
        /// How it applies.
        operation: ModifierOperation,
    },
    /// `modifier remove`.
    Remove {
        /// The `namespace:path` of the modifier.
        id: &'a str,
    },
    /// `modifier value get`.
    Modifier {
        /// The `namespace:path` of the modifier.
        id: &'a str,
        /// The scale of the result.
        scale: f64,
    },
}

/// What a request answers.
#[derive(Debug, Clone)]
pub struct AttributeAnswer {
    /// Vanilla's message.
    pub said: Text,
    /// What `execute store` reads.
    pub result: i32,
    /// Whether something changed, which operators and the log hear of.
    pub changed: bool,
}

/// The attribute, the entity and the name that messages call it by.
struct Asked<'a> {
    kind: &'static Kind,
    entity: &'a Entity,
    who: String,
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "vanilla cuts the scaled value to an int"
)]
fn told(value: f64, scale: f64, said: Text) -> AttributeAnswer {
    AttributeAnswer {
        said,
        result: (value * scale) as i32,
        changed: false,
    }
}

fn changed(said: Text) -> AttributeAnswer {
    AttributeAnswer {
        said,
        result: 1,
        changed: true,
    }
}

/// The ID as the instance keeps it, without `minecraft:`.
fn short(id: &str) -> &str {
    id.strip_prefix("minecraft:").unwrap_or(id)
}

/// The ID as messages show it, with its namespace.
fn full(id: &str) -> String {
    if id.contains(':') {
        String::from(id)
    } else {
        format!("minecraft:{id}")
    }
}

impl Asked<'_> {
    fn find(&self, ctx: &mut Ctx, id: &str) -> Result<Option<AttributeModifier>, Error> {
        let all = target::modifiers(ctx, self.entity, self.kind.name)?;
        Ok(all.into_iter().find(|m| short(&m.id) == short(id)))
    }

    fn missing(&self, id: &str) -> Error {
        let (name, who, id) = (self.kind.called, &self.who, full(id));
        Error::from(format!(
            "Attribute {name} for entity {who} has no modifier {id}"
        ))
    }

    fn ask(&self, ctx: &mut Ctx, request: AttributeRequest<'_>) -> Result<AttributeAnswer, Error> {
        let (name, who) = (self.kind.called, &self.who);
        match request {
            AttributeRequest::Value { scale } => {
                let base = target::base(ctx, self.entity, self.kind.name)?;
                let modifiers = target::modifiers(ctx, self.entity, self.kind.name)?;
                let value = self.kind.total(base, &modifiers);
                let said = text!("Value of attribute {name} for entity {who} is {value:?}");
                Ok(told(value, scale, said))
            }
            AttributeRequest::Base { scale } => {
                let value = target::base(ctx, self.entity, self.kind.name)?;
                let said = text!("Base value of attribute {name} for entity {who} is {value:?}");
                Ok(told(value, scale, said))
            }
            AttributeRequest::Modifier { id, scale } => {
                let found = self.find(ctx, id)?.ok_or_else(|| self.missing(id))?;
                let (id, value) = (full(id), found.amount);
                let said = text!(
                    "Value of modifier {id} on attribute {name} for entity {who} is {value:?}"
                );
                Ok(told(value, scale, said))
            }
            _ => Err(Error::from(String::from("Not a question"))),
        }
    }

    /// Refuses a change that the mob would not heed.
    fn heeds(&self) -> Result<(), Error> {
        if self.entity.player.is_some() || self.kind.mobs {
            return Ok(());
        }
        Err(no_attribute(&self.who, self.kind.called))
    }

    fn keep(
        &self,
        ctx: &mut Ctx,
        store: &mut AttributeStore,
        change: impl FnOnce(&mut saved::Kept),
    ) {
        if self.entity.player.is_some() {
            store.keep(ctx, &self.entity.uuid, self.kind.name, change);
        }
    }

    fn base(
        &self,
        ctx: &mut Ctx,
        store: &mut AttributeStore,
        value: Option<f64>,
    ) -> Result<AttributeAnswer, Error> {
        let value = value.map(|v| self.kind.clamp(v));
        // A read first, so that an entity without the attribute is an error.
        target::base(ctx, self.entity, self.kind.name)?;
        target::set_base(ctx, self.entity, self.kind.name, value)?;
        self.keep(ctx, store, |kept| kept.base = value);
        let (name, who) = (self.kind.called, &self.who);
        Ok(changed(match (value, self.entity.player) {
            (Some(value), _) => {
                text!("Base value for attribute {name} for entity {who} set to {value:?}")
            }
            (None, Some(_)) => {
                let value = self.kind.base;
                text!("Base value for attribute {name} for entity {who} reset to default {value:?}")
            }
            // The default of a mob's type cannot be read until the next tick.
            (None, None) => text!("Base value for attribute {name} for entity {who} reset"),
        }))
    }

    fn add(
        &self,
        ctx: &mut Ctx,
        store: &mut AttributeStore,
        modifier: AttributeModifier,
    ) -> Result<AttributeAnswer, Error> {
        let (name, who) = (self.kind.called, &self.who);
        let all = target::modifiers(ctx, self.entity, self.kind.name)?;
        let id = full(&modifier.id);
        if all.iter().any(|m| short(&m.id) == short(&modifier.id)) {
            return Err(Error::from(format!(
                "Modifier {id} is already present on attribute {name} for entity {who}"
            )));
        }
        if all.len() >= MOST_MODIFIERS {
            return Err(Error::from(format!(
                "Attribute {name} for entity {who} has {MOST_MODIFIERS} modifiers already"
            )));
        }
        target::add(ctx, self.entity, self.kind.name, &modifier)?;
        self.keep(ctx, store, |kept| {
            kept.modifiers.retain(|m| m.id != modifier.id);
            kept.modifiers.push(modifier);
        });
        Ok(changed(text!(
            "Added modifier {id} to attribute {name} for entity {who}"
        )))
    }

    fn remove(
        &self,
        ctx: &mut Ctx,
        store: &mut AttributeStore,
        id: &str,
    ) -> Result<AttributeAnswer, Error> {
        if self.find(ctx, id)?.is_none() {
            return Err(self.missing(id));
        }
        target::remove(ctx, self.entity, self.kind.name, id)?;
        self.keep(ctx, store, |kept| {
            kept.modifiers.retain(|m| short(&m.id) != short(id));
        });
        let (name, who, id) = (self.kind.called, &self.who, full(id));
        Ok(changed(text!(
            "Removed modifier {id} from attribute {name} for entity {who}"
        )))
    }
}

fn no_attribute(who: &str, attribute: &str) -> Error {
    Error::from(format!("Entity {who} has no attribute {attribute}"))
}

/// `/attribute`. What it changes of a player is kept in `store`.
///
/// # Errors
///
/// When the entity has no such attribute or modifier, with vanilla's message.
pub fn attribute(
    ctx: &mut Ctx,
    store: &mut AttributeStore,
    entity: &Entity,
    name: &str,
    request: AttributeRequest<'_>,
) -> Result<AttributeAnswer, Error> {
    let who = called(ctx, entity)?;
    let Some(kind) = Kind::named(name) else {
        return Err(no_attribute(&who, name));
    };
    let asked = Asked { kind, entity, who };
    match request {
        AttributeRequest::SetBase(value) => {
            asked.heeds()?;
            asked.base(ctx, store, Some(value))
        }
        AttributeRequest::ResetBase => {
            asked.heeds()?;
            asked.base(ctx, store, None)
        }
        AttributeRequest::Add {
            id,
            amount,
            operation,
        } => {
            asked.heeds()?;
            let modifier = AttributeModifier {
                id: String::from(short(id)),
                amount,
                operation,
            };
            asked.add(ctx, store, modifier)
        }
        AttributeRequest::Remove { id } => {
            asked.heeds()?;
            asked.remove(ctx, store, id)
        }
        question => asked.ask(ctx, question),
    }
}
