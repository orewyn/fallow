//! What containers hold: as the recording says, and as a player saw their screens.

use std::collections::BTreeMap;

use orewyn::test::View;
use serde_json::Value;

use crate::case::{Pos, pos};

/// Item numbers and counts by container and slot.
pub(crate) type Items = BTreeMap<(Pos, usize), (i32, i32)>;

/// The items of each step of a recording; none for a case without containers.
pub(crate) fn recorded(recording: &Value, item_id: &dyn Fn(&str) -> i32) -> Vec<Items> {
    let steps = recording["items"].as_array().into_iter().flatten();
    steps
        .map(|step| {
            let entries = step.as_array().unwrap().iter();
            entries
                .map(|e| {
                    let slot = usize::try_from(e[3].as_u64().unwrap()).unwrap();
                    let item = item_id(e[4].as_str().unwrap());
                    let count = i32::try_from(e[5].as_i64().unwrap()).unwrap();
                    ((pos(e), slot), (item, count))
                })
                .collect()
        })
        .collect()
}

/// What the screen of the container at `at` held, opened in the step `from` and closed
/// before the step `to`.
pub(crate) fn seen(view: &View, at: Pos, [from, to]: [u64; 2], items: &mut Items) {
    let screen = view
        .log()
        .of_kind("inventory")
        .into_iter()
        .filter(|o| (from..to).contains(&o.step))
        // Window 0 is the player's own inventory.
        .filter_map(|o| {
            let (window, slots) = o.value.split_once(' ')?;
            (window != "0").then(|| slots.to_owned())
        })
        .next_back();
    let screen = screen.unwrap_or_else(|| panic!("no screen of the container at {at:?}"));
    // `[(0, Stack { item: 1, count: 2, damage: 0 }), ...]`
    for entry in screen.split('(').skip(1) {
        let numbers: Vec<i32> = entry
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|n| n.parse().ok())
            .collect();
        let slot = usize::try_from(numbers[0]).unwrap();
        items.insert((at, slot), (numbers[1], numbers[2]));
    }
}
