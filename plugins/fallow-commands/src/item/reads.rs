//! What a command reads of mobs before it runs, which arrives a tick later.

use orewyn::Uuid;
use orewyn::cmd::Entity;
use orewyn::nbt_data::{DataTarget, Tag};
use orewyn::prelude::*;

use super::holder;

/// The reads of what mobs wear.
#[derive(Debug, Default)]
pub(crate) struct MobReads {
    /// The reads that are not answered, with the UUID each is for.
    waiting: Vec<(Ticket, Uuid)>,
    /// The equipment of the mobs that were read, by UUID.
    pub(crate) read: Vec<(Uuid, Vec<Tag>)>,
}

impl MobReads {
    /// Asks for the equipment of each mob of `entities` that has one of the slots `wanted`.
    /// Needs `host:nbt/read`.
    pub(crate) fn new(ctx: &mut Ctx, entities: &[Entity], wanted: &[u16]) -> Result<Self, Error> {
        let mut reads = Self::default();
        for entity in entities.iter().filter(|e| holder::wears(e, wanted)) {
            let ticket = ctx.fetch_data(DataTarget::Entity(entity.uuid), "equipment")?;
            reads.waiting.push((ticket, entity.uuid));
        }
        Ok(reads)
    }

    pub(crate) fn waits(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Takes an answer, and says whether it was one of these reads'.
    pub(crate) fn answer(&mut self, reply: &Answer<Vec<Tag>>) -> bool {
        let Some(at) = self.waiting.iter().position(|w| w.0 == reply.ticket) else {
            return false;
        };
        let (_, uuid) = self.waiting.swap_remove(at);
        // A mob that is gone answers an error and holds nothing.
        let tags = reply.result.clone().unwrap_or_default();
        self.read.push((uuid, tags));
        true
    }
}
