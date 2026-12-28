//! `/item replace`, `fill`, `override` and `modify`, with vanilla's slot names and messages.

pub(crate) mod holder;
mod nbt;
pub(crate) mod said;
pub(crate) mod slots;

use alloc::format;

use orewyn::cmd::Entity;
use orewyn::nbt_data::{DataTarget, Tag};
use orewyn::prelude::*;

pub use slots::ItemSpread;

use holder::{Holder, Side};

/// Where slots are: a block, or entities.
#[derive(Debug, Clone)]
pub enum ItemPlace {
    /// The container at a block.
    Block(BlockPos),
    /// The slots of each of these entities.
    Entities(Vec<Entity>),
}

/// The slots that a slot name of vanilla, such as `hotbar.0` or `armor.*`, means at a place.
#[derive(Debug, Clone)]
pub struct ItemSlots {
    /// The block or the entities.
    pub place: ItemPlace,
    /// The slot name.
    pub name: String,
}

/// What happens to the slots.
#[derive(Debug, Clone)]
pub enum ItemChange {
    /// `... with`: the slots take the one item.
    With(Item, ItemSpread),
    /// `... from`: the slots take what the source slots hold, one after the other.
    From {
        /// How the copies go over the slots.
        spread: ItemSpread,
        /// The slots that are copied.
        source: ItemSlots,
        /// The ID of an item modifier that changes each copy.
        modifier: Option<String>,
    },
    /// `modify`: the ID of an item modifier that changes what each slot holds.
    Modify(String),
}

/// One `/item` command.
#[derive(Debug, Clone)]
pub struct ItemRequest {
    /// The world of the blocks, and of the item modifier.
    pub world: String,
    /// The position of the sender, which the item modifier sees.
    pub at: Vec3,
    /// The slots that change.
    pub target: ItemSlots,
    /// How they change.
    pub change: ItemChange,
}

/// A request that runs, at once or after the instance sent what mobs wear.
#[derive(Debug)]
pub struct ItemJob {
    request: ItemRequest,
    /// The reads that are not answered, with the UUID each is for.
    waiting: Vec<(Ticket, String)>,
    /// The equipment of the mobs that were read, by UUID.
    read: Vec<(String, Vec<Tag>)>,
}

impl ItemJob {
    /// Checks the request and asks for what the mobs wear that it has to read: those of the
    /// source, and those of the target of `modify`. Needs `host:nbt/read` for them.
    ///
    /// # Errors
    ///
    /// When a slot name or the item modifier is unknown, with vanilla's message.
    pub fn new(ctx: &mut Ctx, request: ItemRequest) -> Result<Self, Error> {
        let wanted = slots::parse(&request.target.name)?;
        let read_from = match &request.change {
            ItemChange::With(..) => None,
            ItemChange::From {
                source, modifier, ..
            } => {
                if let Some(modifier) = modifier {
                    check_modifier(ctx, &request.world, modifier)?;
                }
                Some((&source.place, slots::parse(&source.name)?))
            }
            ItemChange::Modify(modifier) => {
                check_modifier(ctx, &request.world, modifier)?;
                Some((&request.target.place, wanted))
            }
        };
        let mut waiting = Vec::new();
        if let Some((ItemPlace::Entities(entities), wanted)) = read_from {
            for entity in entities.iter().filter(|e| holder::wears(e, &wanted)) {
                let ticket = ctx.fetch_data(DataTarget::Entity(&entity.uuid), "equipment")?;
                waiting.push((ticket, entity.uuid.clone()));
            }
        }
        Ok(Self {
            request,
            waiting,
            read: Vec::new(),
        })
    }

    /// Whether the job still waits for `#[orewyn::data_read]`.
    #[must_use]
    pub fn waits(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Takes an answer, and says whether it was one of this job's.
    pub fn answer(&mut self, reply: &Answer<Vec<Tag>>) -> bool {
        let Some(at) = self.waiting.iter().position(|w| w.0 == reply.ticket) else {
            return false;
        };
        let (_, uuid) = self.waiting.swap_remove(at);
        // A mob that is gone answers an error and holds nothing.
        let tags = reply.result.clone().unwrap_or_default();
        self.read.push((uuid, tags));
        true
    }

    /// Changes the slots, and says how many it changed and vanilla's answer.
    ///
    /// # Errors
    ///
    /// When a position is not loaded or no container, or the slots do not exist, with
    /// vanilla's message.
    pub fn finish(self, ctx: &mut Ctx) -> Result<(u32, Text), Error> {
        let request = &self.request;
        let world = ctx.world(&request.world)?;
        let copies = match &request.change {
            ItemChange::With(item, _) => Vec::from([Some(item.clone())]),
            ItemChange::From {
                source, modifier, ..
            } => self.copies(ctx, world, source, modifier.as_deref())?,
            ItemChange::Modify(_) => Vec::new(),
        };
        let wanted = slots::parse(&request.target.name)?;
        let mut targets = Holder::of(ctx, world, &request.target.place, Side::Target, &self.read)?;
        let mut counts = Vec::new();
        for target in &mut targets {
            let found = wanted.iter().copied().filter(|&slot| target.has(slot));
            let changes = match &request.change {
                ItemChange::Modify(modifier) => {
                    let mut changes = Vec::new();
                    for slot in found {
                        let now = target.get(slot);
                        let new = self.modified(ctx, world, Some(modifier.as_str()), now)?;
                        changes.push((slot, new));
                    }
                    changes
                }
                ItemChange::With(_, spread) | ItemChange::From { spread, .. } => {
                    spread.over(found, &copies)
                }
            };
            target.put(ctx, &changes)?;
            counts.push(changes.len());
        }
        said::said(ctx, request, &targets, &counts)
    }

    /// What the source slots hold, as the modifier leaves it.
    fn copies(
        &self,
        ctx: &mut Ctx,
        world: WorldHandle,
        source: &ItemSlots,
        modifier: Option<&str>,
    ) -> Result<Vec<Option<Item>>, Error> {
        let wanted = slots::parse(&source.name)?;
        let holders = Holder::of(ctx, world, &source.place, Side::Source, &self.read)?;
        let mut copies = Vec::new();
        for holder in &holders {
            for &slot in wanted.iter().filter(|&&slot| holder.has(slot)) {
                copies.push(self.modified(ctx, world, modifier, holder.get(slot))?);
            }
        }
        if copies.is_empty() {
            let name = &source.name;
            return Err(Error::from(format!("The source does not have slot {name}")));
        }
        Ok(copies)
    }

    /// What `modifier` makes of the item, no more than a stack of it. An empty slot stays
    /// empty.
    fn modified(
        &self,
        ctx: &mut Ctx,
        world: WorldHandle,
        modifier: Option<&str>,
        item: Option<Item>,
    ) -> Result<Option<Item>, Error> {
        let (Some(modifier), Some(item)) = (modifier, item.as_ref()) else {
            return Ok(item);
        };
        let context = LootContext {
            at: Some(self.request.at),
            ..LootContext::default()
        };
        let Some(new) = ctx.modify_item(world, modifier, item, &context)? else {
            return Ok(None);
        };
        let most = ctx.item_properties(new.id())?.max_stack.max(1);
        let amount = u32::from(new.amount()).min(u32::from(most));
        Ok(Some(new.count(u8::try_from(amount).unwrap_or(u8::MAX))))
    }
}

/// Whether the modifier exists, so that empty slots do not hide a wrong ID.
fn check_modifier(ctx: &mut Ctx, world: &str, modifier: &str) -> Result<(), Error> {
    let world = ctx.world(world)?;
    ctx.modify_item(
        world,
        modifier,
        &Item::new("stone"),
        &LootContext::default(),
    )
    .map_err(|_| Error::from(format!("Unknown item modifier '{modifier}'")))?;
    Ok(())
}
