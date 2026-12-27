//! The bars as the world keeps them.

use alloc::collections::BTreeMap;

use orewyn::prelude::*;

use super::{Bar, Bars};

const COLORS: [BarColor; 7] = [
    BarColor::Pink,
    BarColor::Blue,
    BarColor::Red,
    BarColor::Green,
    BarColor::Yellow,
    BarColor::Purple,
    BarColor::White,
];

fn group<const N: usize>(entries: [(&str, DataValue); N]) -> DataValue {
    let entries = entries.map(|(key, value)| (String::from(key), value));
    DataValue::Group(BTreeMap::from(entries))
}

fn write_bar(bar: &Bar) -> DataValue {
    let color = COLORS.iter().position(|c| *c == bar.color);
    let color = color.and_then(|at| i64::try_from(at).ok()).unwrap_or(0);
    group([
        ("id", DataValue::Text(bar.id.clone())),
        ("number", DataValue::Int(bar.number.into())),
        ("name", DataValue::Text(bar.name.clone())),
        ("color", DataValue::Int(color)),
        ("notches", DataValue::Int(bar.notches.into())),
        ("value", DataValue::Int(bar.value.into())),
        ("max", DataValue::Int(bar.max.into())),
        ("visible", DataValue::Bool(bar.visible)),
        ("players", DataValue::Bytes(bar.players.concat())),
    ])
}

pub(super) fn write(bars: &Bars) -> DataValue {
    group([
        ("next", DataValue::Int(bars.next.into())),
        (
            "bars",
            DataValue::List(bars.bars.iter().map(write_bar).collect()),
        ),
    ])
}

/// A bar, or `None` for a value that this version did not write.
fn read_bar(value: &DataValue) -> Option<Bar> {
    let DataValue::Group(of) = value else {
        return None;
    };
    let text = |key| match of.get(key) {
        Some(DataValue::Text(text)) => Some(text.clone()),
        _ => None,
    };
    let int = |key| of.get(key)?.as_int();
    let Some(DataValue::Bytes(players)) = of.get("players") else {
        return None;
    };
    Some(Bar {
        id: text("id")?,
        number: u32::try_from(int("number")?).ok()?,
        name: text("name")?,
        color: *COLORS.get(usize::try_from(int("color")?).ok()?)?,
        notches: u8::try_from(int("notches")?).ok()?,
        value: i32::try_from(int("value")?).ok()?,
        max: i32::try_from(int("max")?).ok()?,
        visible: of.get("visible")?.as_bool()?,
        players: players.as_chunks::<16>().0.to_vec(),
    })
}

pub(super) fn read(value: &DataValue) -> Bars {
    let DataValue::Group(of) = value else {
        return Bars::default();
    };
    let next = of.get("next").and_then(DataValue::as_int);
    let bars = match of.get("bars") {
        Some(DataValue::List(bars)) => bars.iter().filter_map(read_bar).collect(),
        _ => Vec::new(),
    };
    Bars {
        next: next.and_then(|n| u32::try_from(n).ok()).unwrap_or(0),
        bars,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_bar_reads_back() {
        let bars = Bars {
            next: 3,
            bars: Vec::from([Bar {
                id: String::from("minecraft:boss"),
                number: 2,
                name: String::from("\"Boss\""),
                color: BarColor::Purple,
                notches: 12,
                value: 7,
                max: 9,
                visible: false,
                players: Vec::from([[1; 16], [2; 16]]),
            }]),
        };
        assert_eq!(read(&write(&bars)), bars);
    }
}
