//! `/loot`: rolls a loot table and puts what it gives somewhere, with vanilla's messages.

mod said;
mod source;
mod target;

use orewyn::cmd::Entity;
use orewyn::nbt_data::{DataTarget, Tag};
use orewyn::prelude::*;

/// Where the loot comes from. A tool is `mainhand`, `offhand` or an item as a command
/// writes it, and none is an empty hand.
#[derive(Debug, Clone)]
pub enum LootSource {
    /// `loot`: a table by its ID.
    Table(String),
    /// `kill`: what an entity would drop.
    Kill(Entity),
    /// `mine`: what a block would drop.
    Mine {
        /// The block.
        at: BlockPos,
        /// What mines it.
        tool: Option<String>,
    },
    /// `fish`: a catch from a table.
    Fish {
        /// The ID of the table.
        table: String,
        /// Where the line is.
        at: BlockPos,
        /// The rod.
        tool: Option<String>,
    },
}

/// Where the loot goes. A slot is one slot name of vanilla, such as `hotbar.0`, and without
/// a count as many slots are filled as the roll gave stacks.
#[derive(Debug, Clone)]
pub enum LootTarget {
    /// `give`: the inventory of each player.
    Give(Vec<PlayerHandle>),
    /// `insert`: the free room of a container block.
    Insert(BlockPos),
    /// `spawn`: items in the world.
    Spawn(Vec3),
    /// `replace block`: slots of a container block.
    ReplaceBlock {
        /// The block.
        at: BlockPos,
        /// The first slot.
        slot: String,
        /// How many slots.
        count: Option<u32>,
    },
    /// `replace entity`: slots of entities.
    ReplaceEntity {
        /// The entities.
        targets: Vec<Entity>,
        /// The first slot.
        slot: String,
        /// How many slots.
        count: Option<u32>,
    },
}

/// One `/loot` command.
#[derive(Debug, Clone)]
pub struct LootRequest {
    /// The ID of the world of the sender.
    pub world: String,
    /// The position of the sender.
    pub at: Vec3,
    /// Who runs it, whose hands `mainhand` and `offhand` mean.
    pub executor: Option<Entity>,
    /// Where the loot comes from.
    pub source: LootSource,
    /// Where it goes.
    pub target: LootTarget,
}

/// A request that runs, at once or after the instance sent the data of a mob.
#[derive(Debug)]
pub struct LootJob {
    request: LootRequest,
    /// The read that is not answered.
    waiting: Option<Ticket>,
    /// What the read gave.
    data: Vec<Tag>,
}

impl LootJob {
    /// Asks for the data of the mob that the roll depends on, if there is one. Needs
    /// `host:nbt/read` for it.
    ///
    /// # Errors
    ///
    /// When the host refuses the read.
    pub fn new(ctx: &mut Ctx, request: LootRequest) -> Result<Self, Error> {
        let waiting = match source::needed(&request) {
            Some((uuid, path)) => Some(ctx.fetch_data(DataTarget::Entity(uuid), path)?),
            None => None,
        };
        Ok(Self {
            request,
            waiting,
            data: Vec::new(),
        })
    }

    /// Whether the job still waits for `#[orewyn::data_read]`.
    #[must_use]
    pub fn waits(&self) -> bool {
        self.waiting.is_some()
    }

    /// Takes an answer, and says whether it was this job's.
    pub fn answer(&mut self, reply: &Answer<Vec<Tag>>) -> bool {
        if self.waiting != Some(reply.ticket) {
            return false;
        }
        self.waiting = None;
        // A mob that is gone answers an error and holds nothing.
        self.data = reply.result.clone().unwrap_or_default();
        true
    }

    /// Rolls the source into the target, and says how many stacks went there and vanilla's
    /// answer.
    ///
    /// # Errors
    ///
    /// When there is nothing to roll or nowhere to put it, with vanilla's message.
    pub fn finish(self, ctx: &mut Ctx) -> Result<(u32, Text), Error> {
        let world = ctx.world(&self.request.world)?;
        let rolled = source::roll(ctx, world, &self.request, &self.data)?;
        let used = target::put(ctx, world, &self.request.target, &rolled.items)?;
        let said = said::said(ctx, &used, rolled.table.as_deref());
        Ok((u32::try_from(used.len()).unwrap_or(u32::MAX), said))
    }
}
