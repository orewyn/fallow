//! A block predicate, as `filtered` takes it: `stone`, `#logs`, `oak_log[axis=y]` or
//! `chest{Lock:"key"}`.

use alloc::format;

use orewyn::chunks::tag::Tag;
use orewyn::prelude::*;

use super::{CloneFilter, Kind};
use crate::blocks::namespaced;
use orewyn::nbt;

/// What a block must be.
enum Block {
    Any,
    NotAir,
    One(String),
    Tagged(String),
}

/// A test of a block, its properties and its block entity.
pub(super) struct BlockPredicate {
    block: Block,
    /// `name=value` of the properties that must be so.
    // ponytail: a property that the block has not takes nothing, where vanilla names it.
    // Upgrade path: a call that lists the properties of a block.
    properties: Vec<String>,
    nbt: Option<Tag>,
}

/// Whether `held` has everything that `wanted` has, as vanilla compares NBT.
fn holds(held: &Tag, wanted: &Tag) -> bool {
    match (held, wanted) {
        (Tag::Compound(held), Tag::Compound(wanted)) => wanted
            .iter()
            .all(|(k, v)| held.get(k).is_some_and(|h| holds(h, v))),
        (Tag::List(held), Tag::List(wanted)) if !wanted.is_empty() => {
            wanted.iter().all(|v| held.iter().any(|h| holds(h, v)))
        }
        (held, wanted) => held == wanted,
    }
}

impl BlockPredicate {
    pub(super) fn of(ctx: &mut Ctx, filter: CloneFilter<'_>) -> Result<Self, Error> {
        let mut out = Self {
            block: Block::Any,
            properties: Vec::new(),
            nbt: None,
        };
        match filter {
            CloneFilter::All => {}
            CloneFilter::Masked => out.block = Block::NotAir,
            CloneFilter::Matching(text) => out.read(ctx, text)?,
        }
        Ok(out)
    }

    fn read(&mut self, ctx: &mut Ctx, text: &str) -> Result<(), Error> {
        let (head, nbt) = text.find('{').map_or((text, None), |at| {
            let (head, nbt) = text.split_at(at);
            (head, Some(nbt))
        });
        let (id, properties) = match head.split_once('[') {
            Some((id, rest)) => {
                let inside = rest
                    .strip_suffix(']')
                    .ok_or_else(|| Error::new("Expected closing ] for block state properties"))?;
                (id, inside)
            }
            None => (head, ""),
        };
        self.properties = properties
            .split(',')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(String::from)
            .collect();
        self.block = if let Some(tag) = id.strip_prefix('#') {
            let tag = namespaced(tag);
            ctx.block_tag(&tag)
                .map_err(|_| Error::from(format!("Unknown block tag '{tag}'")))?;
            Block::Tagged(tag)
        } else {
            let id = namespaced(id);
            ctx.block_state(&id)
                .map_err(|_| Error::from(format!("Unknown block type '{id}'")))?;
            Block::One(id)
        };
        self.nbt = nbt.map(|nbt| ctx.parse_snbt(nbt)).transpose()?;
        Ok(())
    }

    /// Whether the block of this kind with this block entity passes.
    pub(super) fn takes(
        &self,
        ctx: &mut Ctx,
        kind: &Kind,
        entity: Option<&[u8]>,
    ) -> Result<bool, Error> {
        let (id, properties) = kind.name.split_once('[').unwrap_or((&kind.name, ""));
        let named = match &self.block {
            Block::Any => true,
            Block::NotAir => !kind.properties.air,
            Block::One(wanted) => wanted == id,
            Block::Tagged(tag) => ctx.block_tagged(id, tag)?,
        };
        let properties = properties.strip_suffix(']').unwrap_or(properties);
        let has = |wanted: &String| properties.split(',').any(|p| p == wanted);
        let data = self.nbt.as_ref().is_none_or(|wanted| {
            entity
                .and_then(|nbt| nbt::read_unnamed(nbt).ok())
                .is_some_and(|held| holds(&Tag::Compound(held), wanted))
        });
        Ok(named && self.properties.iter().all(has) && data)
    }
}
