//! `/attribute`, with vanilla's messages.

mod answer;
mod kinds;
mod saved;
mod target;

use alloc::format;

use orewyn::cmd::Entity;
use orewyn::players::AttributeModifier;
use orewyn::prelude::*;

use crate::teleport::called;
pub use answer::{AttributeAnswer, AttributeRequest};
use answer::{changed, told};
use kinds::Kind;
pub use saved::AttributeStore;

/// The most modifiers that the instance keeps on one attribute.
const MOST_MODIFIERS: usize = 64;

/// The attribute, the entity and the name that messages call it by.
struct Asked<'a> {
    kind: Kind,
    entity: &'a Entity,
    who: String,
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
                let value = target::value(ctx, self.entity, self.kind.name)?;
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

    fn keep(
        &self,
        ctx: &mut Ctx,
        store: &mut AttributeStore,
        change: impl FnOnce(&mut saved::Kept),
    ) {
        if self.entity.player.is_some() {
            store.keep(ctx, self.entity.uuid, self.kind.name, change);
        }
    }

    fn base(
        &self,
        ctx: &mut Ctx,
        store: &mut AttributeStore,
        value: Option<f64>,
    ) -> Result<AttributeAnswer, Error> {
        let value = value.map(|v| self.kind.clamp(v));
        // A read first, so that what is no player or mob is an error. Not of the base, which
        // nothing knows of the speed of some mobs before it is set.
        target::modifiers(ctx, self.entity, self.kind.name)?;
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

/// `/attribute`. What it changes of a player is kept in `store`.
///
/// # Errors
///
/// When there is no such attribute or modifier, with vanilla's message.
pub fn attribute(
    ctx: &mut Ctx,
    store: &mut AttributeStore,
    entity: &Entity,
    name: &str,
    request: AttributeRequest<'_>,
) -> Result<AttributeAnswer, Error> {
    let who = called(ctx, entity)?;
    let Some(kind) = Kind::named(name) else {
        return Err(Error::from(format!("Entity {who} has no attribute {name}")));
    };
    let asked = Asked { kind, entity, who };
    match request {
        AttributeRequest::SetBase(value) => asked.base(ctx, store, Some(value)),
        AttributeRequest::ResetBase => asked.base(ctx, store, None),
        AttributeRequest::Add {
            id,
            amount,
            operation,
        } => {
            let modifier = AttributeModifier {
                id: String::from(short(id)),
                amount,
                operation,
            };
            asked.add(ctx, store, modifier)
        }
        AttributeRequest::Remove { id } => asked.remove(ctx, store, id),
        question => asked.ask(ctx, question),
    }
}
