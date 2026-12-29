//! What `/attribute` changed of each player, kept in the player data, as the instance
//! forgets it when the player leaves (ADR-0048).

use alloc::collections::BTreeMap;

use orewyn::Uuid;
use orewyn::players::{AttributeModifier, ModifierOperation};
use orewyn::prelude::*;

/// The key of the value in the player data.
const KEY: &str = "fallow:commands/attribute/kept";

/// What was changed of one attribute.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Kept {
    pub(super) base: Option<f64>,
    pub(super) modifiers: Vec<AttributeModifier>,
}

/// The changes of one player, by the name of the attribute.
type Changes = BTreeMap<String, Kept>;

/// What `/attribute` keeps of the players it changed. A write reaches the player data at
/// the end of the tick, so the changes of one tick are read back from here.
#[derive(Debug, Default)]
pub struct AttributeStore {
    players: BTreeMap<Uuid, Changes>,
}

const OPERATIONS: [ModifierOperation; 3] = [
    ModifierOperation::AddValue,
    ModifierOperation::AddMultipliedBase,
    ModifierOperation::AddMultipliedTotal,
];

fn read_modifier((id, value): (&String, &DataValue)) -> Option<AttributeModifier> {
    let [amount, operation] = value.as_list()? else {
        return None;
    };
    let (DataValue::Float(amount), Some(operation)) = (amount, operation.as_int()) else {
        return None;
    };
    Some(AttributeModifier {
        id: id.clone(),
        amount: *amount,
        operation: *OPERATIONS.get(usize::try_from(operation).ok()?)?,
    })
}

fn read_kept((name, value): (&String, &DataValue)) -> Option<(String, Kept)> {
    let group = value.as_group()?;
    let base = match group.get("base") {
        Some(DataValue::Float(base)) => Some(*base),
        _ => None,
    };
    let modifiers = group.get("modifiers").and_then(DataValue::as_group);
    let modifiers = modifiers.into_iter().flatten();
    let modifiers = modifiers.filter_map(read_modifier).collect();
    Some((name.clone(), Kept { base, modifiers }))
}

fn read(value: &DataValue) -> Changes {
    let all = value.as_group().into_iter().flatten();
    all.filter_map(read_kept).collect()
}

fn write_modifier(modifier: &AttributeModifier) -> (String, DataValue) {
    let operation = OPERATIONS.iter().position(|o| *o == modifier.operation);
    let operation = operation.and_then(|i| i64::try_from(i).ok()).unwrap_or(0);
    let value = Vec::from([DataValue::Float(modifier.amount), DataValue::Int(operation)]);
    (modifier.id.clone(), DataValue::List(value))
}

fn write(changes: &Changes) -> DataValue {
    let all = changes.iter().map(|(name, kept)| {
        let modifiers = kept.modifiers.iter().map(write_modifier).collect();
        let mut group = BTreeMap::from([("modifiers".to_string(), DataValue::Group(modifiers))]);
        if let Some(base) = kept.base {
            group.insert("base".to_string(), DataValue::Float(base));
        }
        (name.clone(), DataValue::Group(group))
    });
    DataValue::Group(all.collect())
}

impl AttributeStore {
    /// The changes of the player, read from the player data when first needed. An instance
    /// that does not keep players has none, and keeps them here until it stops.
    fn of(&mut self, ctx: &Ctx, uuid: Uuid) -> &mut Changes {
        self.players.entry(uuid).or_insert_with(|| {
            let data = ctx.player_data(uuid).ok();
            let kept = data.and_then(|d| d.get(KEY));
            kept.as_ref().map(read).unwrap_or_default()
        })
    }

    /// Changes what is kept of `attribute` of the player and stores it.
    pub(super) fn keep(
        &mut self,
        ctx: &mut Ctx,
        uuid: Uuid,
        attribute: &str,
        change: impl FnOnce(&mut Kept),
    ) {
        let changes = self.of(ctx, uuid);
        change(changes.entry(attribute.to_string()).or_default());
        changes.retain(|_, kept| *kept != Kept::default());
        let value = write(changes);
        if let Err(why) = ctx.set_player_data(uuid, KEY, value) {
            ctx.warn(why.message());
        }
    }

    /// Gives a player who joined what `/attribute` had changed.
    ///
    /// # Errors
    ///
    /// When the handle is stale.
    pub fn joined(&mut self, ctx: &mut Ctx, player: PlayerHandle, uuid: Uuid) -> Result<(), Error> {
        self.players.remove(&uuid);
        for (name, kept) in self.of(ctx, uuid).clone() {
            if let Some(base) = kept.base {
                ctx.set_attribute(player, &name, base)?;
            }
            for modifier in &kept.modifiers {
                ctx.add_attribute_modifier(player, &name, modifier)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_is_read_back() {
        let modifier = AttributeModifier {
            id: "acme:boots".to_string(),
            amount: 0.5,
            operation: ModifierOperation::AddMultipliedTotal,
        };
        let changes = Changes::from([
            (
                "movement_speed".to_string(),
                Kept {
                    base: Some(0.2),
                    modifiers: Vec::from([modifier]),
                },
            ),
            ("gravity".to_string(), Kept::default()),
        ]);
        assert_eq!(read(&write(&changes)), changes);
    }
}
