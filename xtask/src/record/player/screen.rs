//! What a player's client shows of the packets that it was sent.

use std::collections::BTreeMap;

use orewyn_testclient::protocol::generated::play::Clientbound;
use orewyn_testclient::protocol::generated::types::{DataComponent, EntityDataValue, ItemStack};

/// What the client shows.
#[derive(Default)]
pub(super) struct Screen {
    pub(super) open: Option<i32>,
    /// The item, count and damage of each slot that holds something.
    pub(super) slots: Option<BTreeMap<usize, (i32, i32, i32)>>,
    pub(super) data: BTreeMap<i16, i16>,
    pub(super) level: i32,
    /// The stacks of the item entities that appeared since the last look, by entity.
    pub(super) drops: BTreeMap<i32, (i32, i32)>,
}

impl Screen {
    pub(super) fn take(&mut self, packet: &Clientbound) {
        match packet {
            Clientbound::OpenScreen(s) => self.open = Some(s.container_id.0),
            Clientbound::ContainerSetContent(c) if Some(c.container_id.0) == self.open => {
                let slots = c.items.iter().enumerate();
                self.slots = Some(slots.filter_map(|(i, s)| Some((i, stack(s)?))).collect());
            }
            Clientbound::ContainerSetSlot(c) if Some(c.container_id.0) == self.open => {
                if let (Some(slots), Ok(slot)) = (&mut self.slots, usize::try_from(c.slot)) {
                    match stack(&c.item) {
                        Some(held) => slots.insert(slot, held),
                        None => slots.remove(&slot),
                    };
                }
            }
            Clientbound::ContainerSetData(d) if Some(d.container_id.0) == self.open => {
                self.data.insert(d.id, d.value);
            }
            Clientbound::SetExperience(e) => self.level = e.level.0,
            Clientbound::SetEntityData(d) => {
                let held = d.values.items().iter().find_map(|(_, v)| match v {
                    EntityDataValue::ItemStack { value } => stack(value),
                    _ => None,
                });
                if let Some((item, count, _)) = held {
                    self.drops.insert(d.id.0, (item, count));
                }
            }
            _ => {}
        }
    }
}

/// The item, count and damage of a stack.
fn stack(wire: &ItemStack) -> Option<(i32, i32, i32)> {
    let ItemStack::Stack {
        count,
        item,
        components,
    } = wire
    else {
        return None;
    };
    let damage = components.changes.added.iter().find_map(|c| match c {
        DataComponent::Damage { value } => Some(value.0),
        _ => None,
    });
    Some((item.0, count.0, damage.unwrap_or(0)))
}
