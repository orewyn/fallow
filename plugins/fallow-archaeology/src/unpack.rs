//! The one item of a suspicious block, rolled from its loot table at the first stroke.

use orewyn::blocks::Level;
use orewyn::nbt::{self, Compound, Tag};
use orewyn::prelude::*;

const TABLE: &str = "LootTable";
const SEED: &str = "LootTableSeed";
const ITEM: &str = "item";
const DIRECTION: &str = "hit_direction";

/// The block entity of a suspicious block.
pub(crate) struct Buried(Compound);

impl Buried {
    /// The block entity at `at`, if there is one.
    pub(crate) fn read(level: &mut Level<'_>, at: BlockPos) -> Result<Option<Self>, Error> {
        let bytes = level.block_entity(at)?;
        Ok(bytes.and_then(|b| nbt::read_unnamed(&b).ok()).map(Self))
    }

    /// The bytes of the block entity.
    pub(crate) fn bytes(&self) -> Vec<u8> {
        nbt::write_unnamed(&self.0)
    }

    /// The side that the first stroke came from, which the item comes out of.
    pub(crate) fn side(&self) -> Option<i32> {
        match self.0.get(DIRECTION) {
            Some(Tag::Int(side)) => Some(*side),
            _ => None,
        }
    }

    pub(crate) fn set_side(&mut self, side: Option<u8>) {
        match side {
            Some(side) => self.0.insert(DIRECTION.into(), Tag::Int(side.into())),
            None => self.0.remove(DIRECTION),
        };
    }

    /// Rolls the loot table that the block still has, for the player who brushes it, and
    /// tells their advancements. A table that cannot be rolled stays.
    pub(crate) fn unpack(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        at: BlockPos,
        player: PlayerHandle,
    ) -> Result<(), Error> {
        let Some(Tag::String(table)) = self.0.get(TABLE) else {
            return Ok(());
        };
        let table: String = table.clone();
        let seed = match self.0.get(SEED) {
            Some(Tag::Long(seed)) => *seed,
            _ => 0,
        };
        let brush = Item::new("brush");
        let [x, y, z] = [at.x, at.y, at.z].map(|c| f64::from(c) + 0.5);
        #[expect(clippy::cast_possible_truncation, reason = "a few levels of luck")]
        let luck = ctx.attribute_value(player, "luck")? as f32;
        let context = LootContext {
            at: Some(Vec3 { x, y, z }),
            tool: Some(&brush),
            by_player: true,
            luck,
            seed,
            ..LootContext::default()
        };
        let rolled = ctx.roll_loot_with(world, &table, &context)?;
        self.0.remove(TABLE);
        self.0.remove(SEED);
        if let Some(item) = rolled.first() {
            self.0.insert(ITEM.into(), stored(item));
        }
        ctx.raise_player_generates_container_loot(player, &table)
    }

    /// Takes the item out, as a stack of at most `most`.
    // ponytail: the rest of a larger stack goes, as vanilla's `split` leaves it in a block
    // that turns into plain sand.
    pub(crate) fn take(&self, most: u8) -> Option<Item> {
        let Some(Tag::Compound(stack)) = self.0.get(ITEM) else {
            return None;
        };
        let Some(Tag::String(id)) = stack.get("id") else {
            return None;
        };
        let count = match stack.get("count") {
            Some(Tag::Int(count)) => u8::try_from(*count).unwrap_or(u8::MAX),
            _ => 1,
        };
        let mut item = Item::new(id).count(count.min(most));
        if let Some(Tag::Compound(components)) = stack.get("components") {
            for (id, value) in components {
                item = item.component(id, value.clone());
            }
        }
        Some(item)
    }
}

/// `item` as the block entity keeps its stack.
fn stored(item: &Item) -> Tag {
    let components: Compound = item
        .components()
        .map(|(id, value)| (id.into(), value.clone()))
        .collect();
    let mut stack = Compound::default();
    stack.insert("id".into(), Tag::String(item.id().into()));
    stack.insert("count".into(), Tag::Int(item.amount().into()));
    if !components.is_empty() {
        stack.insert("components".into(), Tag::Compound(components));
    }
    Tag::Compound(stack)
}
